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
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::{
    CapEnd, Coord, DrawnOn, Evaluation, LoopProgram, Mate, MateFault, MateSense, Node,
    NodeErrorKind, NodeStanding, Operand, Orientation, ProfileDoc, ProfileProgram, RecipeNodeId,
    Sensed, SignedAxis, TargetAxis, VarId,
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
                    .expect("finite corners")
                    .into(),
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
            slide: editor_core::straight(),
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
        vec![fixture::fname(
            body,
            editor_core::test_support::cap_role(&doc, body, end, geom_core::Tol::witness()),
        )],
    );
    let mate = Mate {
        on: RoleRead::through(Operand::Var(own), PoseRole::Xy),
        to: fixture::plane(cap).into(),
        sensed: Some(Sensed {
            sense: MateSense::Same,
            orient,
        }),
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
                    .expect("finite corners")
                    .into(),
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
            slide: editor_core::straight(),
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
            slide: editor_core::straight(),
        },
    );
    let (doc, placement) = fixture::insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(source))),
    );
    let start = Operand::select(
        Operand::from(source),
        vec![fixture::fname(
            source,
            editor_core::test_support::cap_role(
                &doc,
                source,
                CapEnd::Start,
                geom_core::Tol::witness(),
            ),
        )],
    );
    let mate = Mate {
        on: fixture::plane(start).into(),
        to,
        sensed: Some(Sensed::new(MateSense::Same)),
    };
    let (doc, _) = fixture::mated(doc, placement, mate, &[]);
    (doc, placement)
}

/// `node`'s result: `Ok` where it built, its refusal, or `None` where it
/// never ran for a refused input.
fn outcome(ev: &Evaluation<f64>, node: RecipeNodeId) -> Result<(), Option<&NodeErrorKind>> {
    match ev.usable(node) {
        Ok(_) => Ok(()),
        Err(NodeStanding::Failed { .. }) => Err(Some(
            &fixture::own_failure(ev, node)
                .expect("a failed node's own error")
                .kind,
        )),
        Err(NodeStanding::Poisoned { .. }) => Err(None),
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

/// The edge of the least turn's band over `arm`: its pole verdict's
/// (`Kε` over the arm, narrowing as the arm grows) or its
/// conditioning's (`2·arm/R`, widening), whichever is wider. The two
/// meet at `√(Kε·R/2)`: about `0.16 m` at `ε = 1e-9`, `160 m` at `1e-6`
/// (`R` grows as `ε` does), so a row's arms sit on either side of it
/// depending on the run.
fn band(arm: f64) -> f64 {
    let tol = Tol::witness();
    (tol.k() * tol.eps() / arm).max(geom_core::test_support::least_turn_band_edge(tol, arm))
}

/// The widest band over an arm in `[lo, hi]`: at one end, the band
/// being the larger of a falling and a rising edge.
fn widest(lo: f64, hi: f64) -> f64 {
    band(lo).max(band(hi))
}

/// The narrowest band over an arm in `[lo, hi]`: at an end, or where
/// the two edges meet.
fn narrowest(lo: f64, hi: f64) -> f64 {
    let tol = Tol::witness();
    let meet = (tol.k() * tol.eps() * tol.rounding_reach().get() / 2.0).sqrt();
    let mut least = band(lo).min(band(hi));
    if (lo..=hi).contains(&meet) {
        least = least.min(band(meet));
    }
    least
}

/// **A wide boss drawn on a near-pole datum refuses where the equal
/// cube placed on the face refuses, and a small one builds**: a read of
/// the datum's whole frame uses its roll at the reader's own points. The
/// datum stands flush on a top cap `100` from the origin, under the
/// backwards orientation, tilted between the bands of a unit boss (its
/// arm its reach about the frame's origin and the cap's `100`) and of a
/// cube of side `500` placed on the cap (`500·√3 + 100`). The cap stands
/// far enough out that the unit boss's arm is past the pole edge's
/// reach at every `ε` a run admits ([`band`]), where a cap `10` out is
/// not at `1e-6`. The datum itself decides its pole over the session box
/// alone, so it lands.
#[test]
fn a_boss_on_a_near_pole_datum_is_decided_over_its_own_points() {
    let height = 100.0;
    let small = widest(height - 1.0, height + 2.0);
    let cube = narrowest(
        500.0 * 3f64.sqrt() + height - 1.0,
        500.0 * 3f64.sqrt() + height + 1.0,
    );
    assert!(
        2.0 * small < cube,
        "FIXTURE: the unit boss's band {small} sits inside the cube's {cube}"
    );
    let tilt = (small * cube).sqrt();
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
            .stands()
            .filter_map(|(id, _)| fixture::own_failure(&ev, id))
            .find(|f| datum_backwards(&f.kind, datum))
            .map(|f| &f.kind)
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
        vec![fixture::fname(
            body,
            editor_core::test_support::cap_role(&doc, body, CapEnd::End, geom_core::Tol::witness()),
        )],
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
/// start cap opposed, as a face's chart mates one).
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
            slide: editor_core::straight(),
        },
    );
    let (doc, placement) = fixture::insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(source))),
    );
    let start = Operand::select(
        Operand::from(source),
        vec![fixture::fname(
            source,
            editor_core::test_support::cap_role(
                &doc,
                source,
                CapEnd::Start,
                geom_core::Tol::witness(),
            ),
        )],
    );
    let mate = Mate {
        on: fixture::plane(start).into(),
        to,
        sensed: Some(Sensed {
            sense: MateSense::Opposed,
            orient,
        }),
    };
    let (doc, _) = fixture::mated(doc, placement, mate, &[]);
    (doc, placement)
}

/// **A read of a near-pole datum's `xy` plane is decided at the
/// datum's origin, whatever the reader's reach**: a cube of side `500`
/// rests on the plane. At a tilt inside the band over the datum's own
/// arm (the cap's `100` from the origin) it refuses the datum backwards,
/// though the datum, deciding its pole over the session box alone,
/// lands; at a tilt past that band and inside a boss of its size's on
/// the frame, it builds where that boss refuses.
#[test]
fn a_read_of_a_datums_xy_plane_is_decided_at_its_origin() {
    let height = 100.0;
    let tol = Tol::witness();
    let session = 3f64.sqrt() * geom_core::Lever::<f64>::session_box().length() + height + 1.0;
    let own = (
        narrowest(height - 1.0, height + 1.0),
        widest(height - 1.0, height + 1.0),
    );
    let boss = narrowest(
        500.0 * 2f64.sqrt() + height - 1.0,
        500.0 * 3f64.sqrt() + height + 1.0,
    );
    let pole = tol.k() * tol.eps() / session;
    assert!(
        4.0 * pole < own.0 && 2.0 * own.1 < boss,
        "FIXTURE: the session box's pole {pole}, the datum's own band {own:?} and the boss's \
         {boss} leave room between them"
    );
    let (inside, past) = ((pole * own.0).sqrt(), (own.1 * boss).sqrt());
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

/// The tilt between a unit boss's band and a 500 cube's on a top cap
/// `height` from the origin ([`a_boss_on_a_near_pole_datum_is_decided_over_its_own_points`]).
fn between(height: f64) -> f64 {
    let (small, cube) = (
        2.0 * (2f64.sqrt() + 3.0 * height),
        500.0 * 3f64.sqrt() + height,
    );
    (band(small) * band(cube)).sqrt()
}

/// A world datum `b` placed on the near-pole datum `a` by `mate`, its
/// every value zero: the document and `b`.
fn datum_on_datum(
    doc: ProfileDoc,
    mate: impl FnOnce(VarId) -> Mate<editor_core::Formula>,
) -> (ProfileDoc, RecipeNodeId) {
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, b) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let own = doc.output(b, 0).expect("a datum defines its frame");
    let (doc, _) = fixture::mated(doc, b, mate(own), &[]);
    (doc, b)
}

/// **A datum's `xy` read is at its own origin for its own turn alone**:
/// a datum `b` whose `z` stands on another datum `a`'s roll (its `z` on
/// `a`'s `x`, or its `xy` on `a`'s `yz`) turns with `a`'s roll, so a
/// cube of side 500 on `b`'s `xy` uses `a`'s turn at the cube's own
/// points, and refuses naming `a` where the same cube on `a`'s `yz`
/// does. Reviewers A and B's row.
#[test]
fn a_datums_xy_on_another_datums_roll_carries_that_turn_at_the_readers_points() {
    let height = 10.0;
    let tilt = between(height);
    type Spelling = fn(VarId, VarId) -> Mate<editor_core::Formula>;
    let spellings: [(&str, Spelling); 2] = [
        ("b.z on a.x", |a, b| Mate {
            on: RoleRead::through(Operand::Var(b), PoseRole::Z),
            to: RoleRead::through(Operand::Var(a), PoseRole::X),
            sensed: Some(Sensed {
                sense: MateSense::Same,
                orient: Orientation::new(SignedAxis::PlusY, SignedAxis::PlusX).expect("two axes"),
            }),
        }),
        ("b.xy on a.yz", |a, b| Mate {
            on: RoleRead::through(Operand::Var(b), PoseRole::Xy),
            to: RoleRead::through(Operand::Var(a), PoseRole::Yz),
            sensed: Some(Sensed::new(MateSense::Same)),
        }),
    ];
    for (what, spelling) in spellings {
        let (doc, body, copy) = tilted_block(tilt, height);
        let (doc, a) = datum_on(doc, (body, copy), CapEnd::End, backwards());
        let fa = doc.output(a, 0).expect("a datum defines its frame");
        let (doc, b) = datum_on_datum(doc, |fb| spelling(fa, fb));
        let fb = doc.output(b, 0).expect("a datum defines its frame");
        let (doc, via_b) = cube_on_oriented(
            doc,
            RoleRead::through(Operand::Var(fb), PoseRole::Xy),
            500.0,
            Orientation::IDENTITY,
        );
        let (doc, direct) = cube_on_oriented(
            doc,
            RoleRead::through(Operand::Var(fa), PoseRole::Yz),
            500.0,
            Orientation::IDENTITY,
        );
        let ev = eval(&doc);
        for (who, node) in [("a", a), ("b", b)] {
            let got = outcome(&ev, node);
            assert!(
                got.is_ok(),
                "{what}: datum {who} lands at tilt {tilt}: {got:?}"
            );
        }
        for (how, node) in [("on a's yz", direct), ("on b's xy", via_b)] {
            let got = outcome(&ev, node);
            assert!(
                matches!(got, Err(Some(k)) if datum_backwards(k, a)),
                "{what}: the cube {how} refuses a backwards at tilt {tilt}: {got:?}"
            );
        }
    }
}

/// **A mirror levers a datum's turn twice over the farthest of its body
/// and its plane**: the block's copy, its top cap `60` from the origin,
/// mirrored across the near-pole datum's `yz` slid `500` along its `x`
/// refuses naming the datum, at a tilt where the mirror across the `yz`
/// itself, next to the body, builds. Each arm is twice the body's reach
/// about the datum's origin (at most `3`), the plane's distance from
/// that origin and the cap's from the space's: about `2·60` for the near
/// mirror, `2·(60 + 500)` for the far one. Reviewer A's row.
#[test]
fn a_mirror_across_a_far_slid_datum_plane_is_levered_over_the_plane() {
    let (height, by) = (60.0, 500.0);
    let near = widest(2.0 * height, 2.0 * (height + 4.0));
    let far = narrowest(2.0 * (height + by), 2.0 * (height + by + 4.0));
    assert!(
        2.0 * near < far,
        "FIXTURE: the near mirror's band {near} sits inside the far one's {far}"
    );
    let tilt = (near * far).sqrt();
    let (doc, body, copy) = tilted_block(tilt, height);
    let (doc, datum) = datum_on(doc, (body, copy), CapEnd::End, backwards());
    let own = doc.output(datum, 0).expect("a datum defines its frame");
    let slid = Operand::Pose(Box::new(PoseDef::Slide {
        pose: RoleRead::through(Operand::Var(own), PoseRole::Yz),
        along: RoleRead::through(Operand::Var(own), PoseRole::X),
        by: len(by),
    }));
    let (doc, far) = fixture::insert(
        doc,
        Node::Mirror {
            body: Operand::from(copy).into(),
            plane: RoleRead::plain(slid),
        },
    );
    let (doc, near) = fixture::insert(
        doc,
        Node::Mirror {
            body: Operand::from(copy).into(),
            plane: RoleRead::through(Operand::Var(own), PoseRole::Yz),
        },
    );
    let ev = eval(&doc);
    let got = outcome(&ev, far);
    assert!(
        matches!(got, Err(Some(k)) if datum_backwards(k, datum)),
        "the far mirror refuses the datum backwards at tilt {tilt}: {got:?}"
    );
    let got = outcome(&ev, near);
    assert!(
        got.is_ok(),
        "the near mirror builds at tilt {tilt}: {got:?}"
    );
}

/// **A boss drawn on a datum flush on a face and the same boss drawn on
/// the face's chart agree** (`[placement.datums]` against
/// `[placement]`): one turn, minted over one session-box reach and
/// decided over one carriage, at every tilt off the pole, across caps
/// near and far from the origin and bosses small and large.
#[test]
fn a_boss_on_a_flush_datum_agrees_with_the_same_boss_on_the_faces_chart() {
    for (height, side) in [(0.01, 0.002), (10.0, 300.0)] {
        for e in -20..=-4 {
            let tilt = 10f64.powf(f64::from(e) / 2.0);
            let (doc, body, copy) = tilted_block(tilt, height);
            let (doc, datum) = datum_on(doc, (body, copy), CapEnd::End, backwards());
            let (doc, _, on_datum) = boss_on(doc, datum, side);
            let cap = Operand::select(
                editor_core::BodyRead::plain(Operand::from(copy)),
                vec![fixture::fname(
                    body,
                    editor_core::test_support::cap_role(
                        &doc,
                        body,
                        CapEnd::End,
                        geom_core::Tol::witness(),
                    ),
                )],
            );
            let chart = Operand::Pose(Box::new(PoseDef::FaceChart {
                face: cap,
                orient: backwards(),
                spin: ang(0.0),
                slides: [len(0.0), len(0.0)],
            }));
            let (doc, profile) = fixture::insert(
                doc,
                Node::Profile(ProfileProgram {
                    loops: vec![
                        LoopProgram::polygon([(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)])
                            .expect("finite corners")
                            .into(),
                    ],
                    ids: Vec::new(),
                    on: Some(DrawnOn {
                        frame: chart,
                        faces: Vec::new(),
                    }),
                }),
            );
            let (doc, on_chart) = fixture::insert(
                doc,
                Node::Extrude {
                    profile: profile.into(),
                    distance: len(side),
                    slide: editor_core::straight(),
                },
            );
            let ev = eval(&doc);
            let (d, c) = (outcome(&ev, on_datum), outcome(&ev, on_chart));
            assert_eq!(
                d.is_ok(),
                c.is_ok(),
                "cap {height}, side {side}, tilt {tilt:e}: on the datum {d:?}, on the chart {c:?}"
            );
        }
    }
}

/// **A chain of datums each reading the one before twice holds each
/// chart once**: ten datums, each plane-mated on the previous one's
/// `xy` and slid along its `x` and `y`. The last holds each chart before it at
/// most twice (read at its datum's origin, and at the reader's points),
/// where a list kept whole doubles at every link. Reviewer A's row.
#[test]
fn a_chain_of_datums_reading_each_other_twice_holds_each_chart_once() {
    let mut doc = ProfileDoc::empty_derived("datum_chain", Tol::witness());
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (next, first) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    doc = next;
    let mut prev = first;
    for _ in 0..10 {
        let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
        let (next, datum) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
        let own = next.output(datum, 0).expect("a datum defines its frame");
        let before = next.output(prev, 0).expect("a datum defines its frame");
        let mate = Mate {
            on: RoleRead::through(Operand::Var(own), PoseRole::Xy),
            to: RoleRead::through(Operand::Var(before), PoseRole::Xy),
            sensed: Some(Sensed::new(MateSense::Same)),
        };
        let along = |role| Coord::SlideAlong(RoleRead::through(Operand::Var(before), role));
        let (next, _) = fixture::mated(
            next,
            datum,
            mate,
            &[
                (along(PoseRole::X), len(1.0)),
                (along(PoseRole::Y), len(0.0)),
            ],
        );
        doc = next;
        prev = datum;
    }
    let ev = eval(&doc);
    let Ok(last) = ev.usable(prev) else {
        let failed: Vec<_> = ev
            .stands()
            .filter_map(|(id, _)| fixture::own_failure(&ev, id))
            .collect();
        panic!("the last datum lands: {failed:?}")
    };
    let held = format!("{:?}", last.payload).matches("Pending {").count();
    assert!(
        held <= 20,
        "the last datum holds {held} charts, for ten datums before it"
    );
}

/// **A datum's slides along two nearly parallel read directions place
/// it at the sum of its slides, or refuse typed**: a datum flush on a
/// cap `1` from the origin, slid `0.7` along another datum's `x` and
/// `−0.4` along that `x` spun `α` about its `z`. It decides the slides'
/// independence at its own node over the session box, as any placement
/// does (`[placement.values]`; the box read from below, its half-width
/// `E`), and the datum stands
/// at the cap's foot plus each value along its own direction, to within
/// the band, wherever that verdict passes. Below its edge it refuses
/// `ReadSlidesDoNotSpan`. Between the two the verdict is the band's, and
/// either is typed: nothing is solved, so no `α` overflows.
///
/// Below about `1.5e-8` the Gram determinant of the two directions,
/// `1 − cos²α`, is exactly zero at `f64`; wherever the sweep holds an `α`
/// that small past the verdict's edge (at `ε` 1e-9 and 1e-12), the datum
/// lands there. A fold seats a plane mate at its target's foot, so the
/// seat's part in the plane is zero here: the settle's own rows in
/// `mate::value` seat a copy off it.
#[test]
fn a_datums_nearly_parallel_read_slides_place_it_at_their_sum_or_refuse_typed() {
    let tol = Tol::witness();
    let k_eps = tol.k() * tol.eps();
    let (along_x, along_turned, height) = (0.7_f64, -0.4_f64, 1.0);
    let arm = geom_core::tolerance::SESSION_BOX_EXTENT;
    let gram_is_zero = 1.5e-8;
    assert_eq!(
        1.0 - 1e-8_f64.cos().powi(2),
        0.0,
        "FIXTURE: the Gram determinant of two directions 1e-8 apart rounds to zero"
    );
    let alphas = [
        1e-2, 1e-4, 1e-6, 1e-7, 3e-8, 1e-8, 5e-9, 1e-9, 1e-10, 1e-11, 1e-12, 1e-14,
    ];
    let mut landed_where_gram_is_zero = false;
    for alpha in alphas {
        let (doc, body, copy) = tilted_block(0.0, height);
        let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
        let (doc, e) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
        let fe = doc.output(e, 0).expect("a datum defines its frame");
        let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
        let (doc, datum) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
        let own = doc.output(datum, 0).expect("a datum defines its frame");
        let cap = Operand::select(
            editor_core::BodyRead::plain(Operand::from(copy)),
            vec![fixture::fname(
                body,
                editor_core::test_support::cap_role(
                    &doc,
                    body,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                ),
            )],
        );
        let mate = Mate {
            on: RoleRead::through(Operand::Var(own), PoseRole::Xy),
            to: fixture::plane(cap).into(),
            sensed: Some(Sensed::new(MateSense::Same)),
        };
        let turned = Operand::Pose(Box::new(PoseDef::Spin {
            pose: RoleRead::through(Operand::Var(fe), PoseRole::X),
            about: RoleRead::through(Operand::Var(fe), PoseRole::Z),
            by: ang(alpha),
        }));
        let values = [
            (
                Coord::SlideAlong(RoleRead::through(Operand::Var(fe), PoseRole::X)),
                len(along_x),
            ),
            (
                Coord::SlideAlong(RoleRead::plain(turned)),
                len(along_turned),
            ),
        ];
        let (doc, _) = fixture::mated(doc, datum, mate, &values);
        let ev = eval(&doc);
        let margin = alpha.sin() * arm;
        match ev.usable(datum) {
            Ok(v) => {
                let editor_core::ValuePayload::Datum(d) = &v.payload else {
                    panic!("{alpha:e}: the datum's value is a frame")
                };
                assert!(
                    margin >= k_eps / 2.0,
                    "{alpha:e} apart: lands below the verdict's edge"
                );
                let at = d.frame().origin().to_array();
                let sum = [
                    along_x + along_turned * alpha.cos(),
                    along_turned * alpha.sin(),
                    height,
                ];
                for (axis, (got, want)) in at.iter().zip(sum).enumerate() {
                    assert!(
                        (got - want).abs() <= k_eps,
                        "{alpha:e} apart: the origin's {axis} is {got}, the sum's {want}"
                    );
                }
                landed_where_gram_is_zero |= alpha < gram_is_zero;
            }
            Err(NodeStanding::Failed { .. }) => {
                let f = fixture::own_failure(&ev, datum).expect("a failed node's own error");
                assert!(
                    matches!(&f.kind, NodeErrorKind::Mate(m)
                        if matches!(**m, MateFault::NoChart { why: editor_core::NoChartWhy::ReadSlidesDoNotSpan, .. })),
                    "{alpha:e} apart: refuses typed: {:?}",
                    f.kind
                );
                assert!(
                    margin < 2.0 * k_eps,
                    "{alpha:e} apart: refuses past the verdict's edge"
                );
            }
            other => panic!("{alpha:e} apart: the datum runs: {other:?}"),
        }
    }
    if alphas
        .iter()
        .any(|&alpha| alpha < gram_is_zero && alpha.sin() * arm >= 2.0 * k_eps)
    {
        assert!(
            landed_where_gram_is_zero,
            "a datum past the verdict's edge lands where the slides' Gram determinant is zero"
        );
    }
}

/// A cap height whose readers' arms all lie on the pole side of the
/// band ([`band`]): a thirtieth of where its two edges meet, so an arm
/// of up to a few times the height is levered by `Kε` over the arm at
/// every `ε` a run admits.
fn pole_side_height() -> f64 {
    let tol = Tol::witness();
    (tol.k() * tol.eps() * tol.rounding_reach().get() / 2.0).sqrt() / 30.0
}

/// A cube of side `side` standing in the world by its values alone, its
/// start cap centred on `[x, y, z]`: the document, the cube and its copy.
fn cube_at(
    doc: ProfileDoc,
    side: f64,
    [x, y, z]: [f64; 3],
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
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
            slide: editor_core::straight(),
        },
    );
    let (doc, copy) = fixture::in_world_by(
        doc,
        source,
        vec![
            (Coord::Spin(Some(TargetAxis::X)), ang(0.0)),
            (Coord::Spin(Some(TargetAxis::Y)), ang(0.0)),
            (Coord::Spin(Some(TargetAxis::Z)), ang(0.0)),
            (Coord::slide(TargetAxis::X), len(x - side / 2.0)),
            (Coord::slide(TargetAxis::Y), len(y - side / 2.0)),
            (Coord::slide(TargetAxis::Z), len(z)),
        ],
    );
    (doc, source, copy)
}

/// A cube of side `side` placed by its own frame mated on the frame
/// `to`: the document and the cube's placement.
fn cube_on_frame(doc: ProfileDoc, to: RoleRead<Operand>, side: f64) -> (ProfileDoc, RecipeNodeId) {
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
            slide: editor_core::straight(),
        },
    );
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::from(source),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let (doc, placed) = fixture::insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(source))),
    );
    let mate = Mate {
        on: RoleRead::plain(frame),
        to,
        sensed: None,
    };
    let (doc, _) = fixture::mated(doc, placed, mate, &[]);
    (doc, placed)
}

/// **A cube placed on a datum's whole frame agrees with the same cube
/// placed on the face the datum is flush on** (`[placement.datums]`
/// against `[placement.mates]`): the cube's frame mated on the datum's
/// lands it where the cube's own `xy` mated on the cap under the
/// datum's orientation does, and the datum's turn is the cap's chart.
/// Its arm is the cube's reach about the datum's origin and the cap's
/// distance from the space's origin, as the direct placement's is its
/// reach about its own origin and the same distance; a reach measured
/// about the space's origin and carried past the datum's would count
/// the cap's distance three times over. The cap stands on the pole side
/// of the band ([`pole_side_height`]), where an arm that long narrows
/// the band: at a tilt between the two, the direct cube refuses and so
/// does the one on the datum. Past the band both build.
#[test]
fn a_cube_on_a_datums_frame_agrees_with_the_same_cube_on_the_face() {
    let height = pole_side_height();
    let side = height / 20.0;
    let near = (height, height + 3.0 * side);
    let tripled = (3.0 * height, 3.0 * height + 3.0 * side);
    assert!(
        2.0 * widest(tripled.0, tripled.1) < narrowest(near.0, near.1),
        "FIXTURE: the band over the cap counted thrice sits inside the band over it once"
    );
    let inside = (widest(tripled.0, tripled.1) * narrowest(near.0, near.1)).sqrt();
    let past = 4.0 * widest(near.0, near.1);
    for (tilt, builds) in [(inside, false), (past, true)] {
        let (doc, body, copy) = tilted_block(tilt, height);
        let (doc, datum) = datum_on(doc, (body, copy), CapEnd::End, backwards());
        let own = doc.output(datum, 0).expect("a datum defines its frame");
        let (doc, on_datum) = cube_on_frame(doc, RoleRead::plain(Operand::Var(own)), side);
        let ev = eval(&doc);
        let got = outcome(&ev, datum);
        assert!(got.is_ok(), "the datum lands at tilt {tilt:e}: {got:?}");
        let got = outcome(&ev, on_datum);
        assert_eq!(
            got.is_ok(),
            builds,
            "the cube on the datum's frame at tilt {tilt:e}: {got:?}"
        );
        if !builds {
            assert!(
                matches!(got, Err(Some(k)) if datum_backwards(k, datum)),
                "the cube on the datum's frame refuses the datum backwards at tilt {tilt:e}: {got:?}"
            );
        }
        let (doc, body, copy) = tilted_block(tilt, height);
        let cap = Operand::select(
            editor_core::BodyRead::plain(Operand::from(copy)),
            vec![fixture::fname(
                body,
                editor_core::test_support::cap_role(
                    &doc,
                    body,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                ),
            )],
        );
        let (direct, placed) = cube_on_oriented(doc, fixture::plane(cap).into(), side, backwards());
        let ev = eval(&direct);
        let got = outcome(&ev, placed);
        if builds {
            assert!(
                got.is_ok(),
                "the cube on the face builds at tilt {tilt:e}: {got:?}"
            );
        } else {
            assert!(
                matches!(got, Err(Some(NodeErrorKind::Mate(f))) if matches!(**f, MateFault::Backwards { .. })),
                "the cube on the face refuses backwards at tilt {tilt:e}: {got:?}"
            );
        }
    }
}

/// **`what` reads a datum's roll beside a cube**: the block tilted
/// `tilt` with its top cap `height` from the origin, a datum flush on
/// that cap under the backwards orientation, a cube of side `side` with
/// its start cap centred on `centre`, and a mirror of the cube across
/// the datum's `yz`, a split of it by that plane, a draft of its wall
/// facing `+y` that takes its neutral plane or its pull from the datum
/// and the other from the cube, a claim that the cube releases along the
/// datum's `x` or has a least draft against it, or a measure from its corner
/// to the datum's `x` axis. The document, the datum and the
/// reader.
fn a_reader_of_a_datum(
    what: &str,
    tilt: f64,
    height: f64,
    side: f64,
    centre: [f64; 3],
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, body, copy) = tilted_block(tilt, height);
    let (doc, datum) = datum_on(doc, (body, copy), CapEnd::End, backwards());
    let own = doc.output(datum, 0).expect("a datum defines its frame");
    let (doc, source, cube) = cube_at(doc, side, centre);
    let yz = RoleRead::through(Operand::Var(own), PoseRole::Yz);
    let (doc, reader) = match what {
        "mirror" => fixture::insert(
            doc,
            Node::Mirror {
                body: Operand::from(cube).into(),
                plane: yz,
            },
        ),
        "split" => fixture::insert(
            doc,
            Node::Split {
                target: Operand::from(cube).into(),
                tool: yz,
            },
        ),
        "draft's neutral plane" | "draft's pull" => {
            let wall = |i| {
                let name = fixture::fname(source, fixture::wall(&doc, source, i));
                fixture::plane(Operand::select(
                    editor_core::BodyRead::plain(Operand::from(cube)),
                    vec![name],
                ))
            };
            // The cube's own plane halfway along `x`, and its normal.
            let own_x = || RoleRead::through(wall(1), PoseRole::Normal);
            let across = RoleRead::plain(Operand::Pose(Box::new(PoseDef::Slide {
                pose: RoleRead::plain(wall(1)),
                along: own_x(),
                by: len(-side / 2.0),
            })));
            let (neutral, pull) = if what == "draft's pull" {
                (across, RoleRead::through(Operand::Var(own), PoseRole::X))
            } else {
                (yz, own_x())
            };
            let face = fixture::fname(source, fixture::wall(&doc, source, 2));
            fixture::insert(
                doc,
                Node::draft(Operand::from(cube), vec![face], neutral, pull, ang(0.05)),
            )
        }
        "release" | "least draft" => {
            let pull = RoleRead::through(Operand::Var(own), PoseRole::X);
            let body = Operand::from(cube);
            let claim = match what {
                "release" => Node::releases(body, pull),
                _ => Node::least_draft(body, None, pull, ang(0.05)),
            };
            fixture::insert(doc, claim)
        }
        "measure" => {
            let corner = Operand::select(
                editor_core::BodyRead::plain(Operand::from(cube)),
                vec![fixture::cap_vertex(
                    source,
                    CapEnd::End,
                    fixture::vpiece(&doc, source, 0, 0),
                )],
            );
            // A measure's reference is a pose variable read plainly, so
            // the datum's `x` is spelled as a definition reading it
            // through its role: slid by nothing.
            let x = Operand::Pose(Box::new(PoseDef::Slide {
                pose: RoleRead::through(Operand::Var(own), PoseRole::X),
                along: RoleRead::through(Operand::Var(own), PoseRole::Y),
                by: len(0.0),
            }));
            fixture::measure_node(
                &doc,
                editor_core::MeasurePrimitive::MinDistance { a: 0, b: 1 },
                vec![corner, x],
            )
        }
        other => panic!("no reader {other}"),
    };
    (doc, datum, reader)
}

/// **A mirror, a split, a draft and a measure reading a datum's roll
/// near its origin are levered about that origin**: a small cube standing
/// at the origin of a datum flush on a cap, mirrored across and split by
/// the datum's `yz`, drafted about that plane and along the datum's `x`,
/// and the distance from its corner to the datum's `x` axis measured. Every read is through the datum's roll. Each reader's reach about the datum's origin is about the
/// cube's, so its arm is that and the cap's distance (twice over for the
/// mirror and the draft), as a profile drawn there is levered; a reach measured about
/// the space's origin and carried past the datum's would count the
/// cap's distance three times over. The cap stands on the pole side of
/// the band ([`pole_side_height`]), so at a tilt between the two each
/// refuses naming the datum, and past the band each builds.
#[test]
fn a_mirror_split_draft_and_measure_near_a_datums_origin_are_levered_about_it() {
    let height = pole_side_height();
    let side = height / 20.0;
    for (what, times) in [
        ("mirror", 2.0),
        ("split", 1.0),
        ("draft's neutral plane", 2.0),
        ("draft's pull", 2.0),
        ("measure", 1.0),
    ] {
        let near = (times * height, times * (height + 3.0 * side));
        let tripled = (times * 3.0 * height, times * (3.0 * height + 3.0 * side));
        assert!(
            2.0 * widest(tripled.0, tripled.1) < narrowest(near.0, near.1),
            "FIXTURE: {what}: the band over the cap counted thrice sits inside the band over it once"
        );
        let inside = (widest(tripled.0, tripled.1) * narrowest(near.0, near.1)).sqrt();
        let past = 4.0 * widest(near.0, near.1);
        for (tilt, builds) in [(inside, false), (past, true)] {
            let (doc, datum, reader) =
                a_reader_of_a_datum(what, tilt, height, side, [0.0, 0.0, height]);
            let ev = eval(&doc);
            let got = outcome(&ev, datum);
            assert!(
                got.is_ok(),
                "{what}: the datum lands at tilt {tilt:e}: {got:?}"
            );
            let got = outcome(&ev, reader);
            if builds {
                assert!(got.is_ok(), "{what}: builds at tilt {tilt:e}: {got:?}");
            } else {
                assert!(
                    matches!(got, Err(Some(k)) if datum_backwards(k, datum)),
                    "{what}: refuses the datum backwards at tilt {tilt:e}: {got:?}"
                );
            }
        }
    }
}

/// **A claim about a mould is levered by its pull's turn once, where a
/// draft is by it twice**: a claim leans no wall, so a turn of its pull
/// turns each face once against it. Both readers are of one cube at the
/// origin of a datum, along that datum's `x`, and the two arms part on each
/// side of the band ([`band`]):
///
/// - on the pole side a longer arm has the narrower band, so between the two
///   the claim refuses and the draft builds;
/// - on the conditioning side it has the wider one, so between the two the
///   claim builds and the draft refuses.
///
/// Red on either side if a claim's pull is carried twice over.
#[test]
fn a_claims_pull_is_carried_once_where_a_drafts_is_carried_twice() {
    for (height, draft_builds) in [(pole_side_height(), true), (4.0 * band_meet(), false)] {
        let side = height / 20.0;
        let once = (height, height + 3.0 * side);
        let twice = (2.0 * once.0, 2.0 * once.1);
        let (narrow, wide) = if draft_builds {
            (twice, once)
        } else {
            (once, twice)
        };
        assert!(
            widest(narrow.0, narrow.1) < 0.9 * narrowest(wide.0, wide.1),
            "FIXTURE: one arm's band sits inside the other's at height {height}"
        );
        let between = (widest(narrow.0, narrow.1) * narrowest(wide.0, wide.1)).sqrt();
        for (what, builds) in [
            ("release", !draft_builds),
            ("least draft", !draft_builds),
            ("draft's pull", draft_builds),
        ] {
            let (doc, datum, reader) =
                a_reader_of_a_datum(what, between, height, side, [0.0, 0.0, height]);
            let ev = eval(&doc);
            let got = outcome(&ev, datum);
            assert!(got.is_ok(), "{what} at {height}: the datum lands: {got:?}");
            let got = outcome(&ev, reader);
            if builds {
                assert!(got.is_ok(), "{what} at {height}: answers: {got:?}");
            } else {
                assert!(
                    matches!(got, Err(Some(k)) if datum_backwards(k, datum)),
                    "{what} at {height}: refuses the datum backwards: {got:?}"
                );
            }
        }
    }
}

/// Where the band's two edges meet ([`band`]): its narrowest point, and
/// the height the rows that stand a reader far from a datum put its cap
/// at, so an arm a few times longer lies on the conditioning side at
/// every `ε` a run admits.
fn band_meet() -> f64 {
    let tol = Tol::witness();
    (tol.k() * tol.eps() * tol.rounding_reach().get() / 2.0).sqrt()
}

/// **A cube on a datum's frame slid far along its `x` is levered where
/// it stands**: its arm is its reach about the datum's origin, which
/// holds the slide, and the cap's distance. The cap stands where the
/// band's edges meet ([`band_meet`]) and the slide three times that out,
/// on the conditioning side, where a longer arm widens the band: at a
/// tilt between the band over the cap alone and the band over the slide
/// and the cap, the slid cube refuses naming the datum, the same cube
/// unslid builds, and past the wider band the slid cube builds too. A
/// reach that left out where the motion stands the cube would land it.
#[test]
fn a_cube_on_a_datums_far_slid_frame_is_levered_where_it_stands() {
    let height = band_meet();
    let (by, side) = (3.0 * height, height / 20.0);
    let unslid = (height, height + 3.0 * side);
    let slid = (by + height, by + height + 3.0 * side);
    assert!(
        2.0 * widest(unslid.0, unslid.1) < narrowest(slid.0, slid.1),
        "FIXTURE: the band over the cap sits inside the band over the slide and the cap"
    );
    let inside = (widest(unslid.0, unslid.1) * narrowest(slid.0, slid.1)).sqrt();
    let past = 4.0 * widest(slid.0, slid.1);
    for (tilt, slide, builds) in [(inside, by, false), (inside, 0.0, true), (past, by, true)] {
        let (doc, body, copy) = tilted_block(tilt, height);
        let (doc, datum) = datum_on(doc, (body, copy), CapEnd::End, backwards());
        let own = doc.output(datum, 0).expect("a datum defines its frame");
        let to = Operand::Pose(Box::new(PoseDef::Slide {
            pose: RoleRead::plain(Operand::Var(own)),
            along: RoleRead::through(Operand::Var(own), PoseRole::X),
            by: len(slide),
        }));
        let (doc, cube) = cube_on_frame(doc, RoleRead::plain(to), side);
        let ev = eval(&doc);
        let got = outcome(&ev, datum);
        assert!(got.is_ok(), "the datum lands at tilt {tilt:e}: {got:?}");
        let got = outcome(&ev, cube);
        if builds {
            assert!(
                got.is_ok(),
                "the cube slid {slide} builds at tilt {tilt:e}: {got:?}"
            );
        } else {
            assert!(
                matches!(got, Err(Some(k)) if datum_backwards(k, datum)),
                "the cube slid {slide} refuses the datum backwards at tilt {tilt:e}: {got:?}"
            );
        }
    }
}

/// **A mirror, a split and a measure of a cube far from a datum's origin
/// are levered where the cube stands**: the cube stands three times the
/// cap's distance out along the datum's `y`, centred on its `yz`, the
/// cap where the band's edges meet ([`band_meet`]). Each reader's arm is
/// the cube's reach about the datum's origin and the cap's distance
/// (twice over for the mirror), on the conditioning side, where a
/// longer arm widens the band: at a tilt between the band over the cap
/// alone and the band over the cube's reach and the cap, each refuses
/// naming the datum, and past the wider band each builds. A reach that
/// left out the reader's own body would land them.
#[test]
fn a_mirror_split_and_measure_far_from_a_datums_origin_are_levered_where_they_stand() {
    let height = band_meet();
    let (out, side) = (3.0 * height, height / 20.0);
    for (what, times) in [("mirror", 2.0), ("split", 1.0), ("measure", 1.0)] {
        let cap = (times * height, times * (height + side));
        let far = (
            times * (out - side + height),
            times * (out + 2.0 * side + height),
        );
        assert!(
            2.0 * widest(cap.0, cap.1) < narrowest(far.0, far.1),
            "FIXTURE: {what}: the band over the cap sits inside the band over the cube and the cap"
        );
        let inside = (widest(cap.0, cap.1) * narrowest(far.0, far.1)).sqrt();
        let past = 4.0 * widest(far.0, far.1);
        for (tilt, builds) in [(inside, false), (past, true)] {
            let (doc, datum, reader) =
                a_reader_of_a_datum(what, tilt, height, side, [0.0, out, height]);
            let ev = eval(&doc);
            let got = outcome(&ev, datum);
            assert!(
                got.is_ok(),
                "{what}: the datum lands at tilt {tilt:e}: {got:?}"
            );
            let got = outcome(&ev, reader);
            if builds {
                assert!(got.is_ok(), "{what}: builds at tilt {tilt:e}: {got:?}");
            } else {
                assert!(
                    matches!(got, Err(Some(k)) if datum_backwards(k, datum)),
                    "{what}: refuses the datum backwards at tilt {tilt:e}: {got:?}"
                );
            }
        }
    }
}

/// **A measure from a point to a datum's plane is levered at the point's
/// foot on the plane**: a cube stands `S` out along `y` from the origin of
/// a datum flush on a cap, and its corner is measured against the
/// datum's `yz` slid `S` along its `x`. The datum's origin is `S` from
/// the plane and `S` from the cube, along directions square to each
/// other, so the point's foot on the plane stands `√2·S` from it, and
/// the turn is read there. The reach handed is the point's distance and
/// the plane's added (projection onto a plane moves no two points
/// apart). The farther of the two would understate it. The cap stands
/// a tenth of where the band's edges meet ([`band_meet`]) from the
/// origin and `S` is four times that point, so every arm lies on the
/// conditioning side. At a tilt between the band over the farther term
/// and the band over the foot's distance, the measure refuses naming
/// the datum. Past the band it builds, and reads the corner's distance
/// from the plane as the datum's frame places it, within `ε`.
#[test]
fn a_measure_from_a_point_to_a_datums_plane_is_levered_at_its_foot() {
    let meet = band_meet();
    let (out, height) = (4.0 * meet, meet / 10.0);
    let side = out / 1000.0;
    let farther = (out - side + height, out + 2.0 * side + 1.1 * height);
    let foot = (
        2f64.sqrt() * out - 2.0 * side + height,
        2f64.sqrt() * out + 2.0 * side + 1.1 * height,
    );
    let summed = (
        2.0 * out - side + height,
        2.0 * out + 2.0 * side + 1.1 * height,
    );
    assert!(
        1.1 * widest(farther.0, farther.1) < narrowest(foot.0, foot.1),
        "FIXTURE: the band over the farther term sits inside the band over the foot"
    );
    let inside = (widest(farther.0, farther.1) * narrowest(foot.0, foot.1)).sqrt();
    let past = 4.0 * widest(summed.0, summed.1);
    for (tilt, builds) in [(inside, false), (past, true)] {
        let (doc, body, copy) = tilted_block(tilt, height);
        let (doc, datum) = datum_on(doc, (body, copy), CapEnd::End, backwards());
        let own = doc.output(datum, 0).expect("a datum defines its frame");
        let (doc, source, cube) = cube_at(doc, side, [0.0, out, height]);
        let corner = Operand::select(
            editor_core::BodyRead::plain(Operand::from(cube)),
            vec![fixture::cap_vertex(
                source,
                CapEnd::End,
                fixture::vpiece(&doc, source, 0, 0),
            )],
        );
        let plane = Operand::Pose(Box::new(PoseDef::Slide {
            pose: RoleRead::through(Operand::Var(own), PoseRole::Yz),
            along: RoleRead::through(Operand::Var(own), PoseRole::X),
            by: len(out),
        }));
        let (doc, measure) = fixture::measure_node(
            &doc,
            editor_core::MeasurePrimitive::Distance { a: 0, b: 1 },
            vec![corner, plane],
        );
        let ev = eval(&doc);
        let Ok(v) = ev.usable(datum) else {
            panic!("the datum lands at tilt {tilt:e}")
        };
        let editor_core::ValuePayload::Datum(d) = &v.payload else {
            panic!("the datum's value is a frame")
        };
        let (o, u) = (d.frame().origin(), d.frame().linear().c0);
        let got = outcome(&ev, measure);
        if builds {
            let Ok(m) = ev.usable(measure) else {
                panic!("the measure builds at tilt {tilt:e}: {got:?}")
            };
            let editor_core::ValuePayload::Measure { value, .. } = &m.payload else {
                panic!("a measure's value is a number")
            };
            // The corner is one of the end cap's four; each stands its own
            // distance from the plane through `o + out·u` along `u`.
            let half = side / 2.0;
            let read = [(-half, -half), (half, -half), (half, half), (-half, half)]
                .into_iter()
                .map(|(x, y)| {
                    let v = geom_core::Point3::new(x, out + y, height + side);
                    ((v - o).dot(u) - out).abs()
                })
                .any(|want| (value - want).abs() <= Tol::witness().eps());
            assert!(
                read,
                "at tilt {tilt:e} the measure reads {value}, no corner's distance from the plane"
            );
        } else {
            assert!(
                matches!(got, Err(Some(k)) if datum_backwards(k, datum)),
                "the measure refuses the datum backwards at tilt {tilt:e}: {got:?}"
            );
        }
    }
}

/// A direction read off a reference frame.
type ReadOff = dyn Fn(VarId) -> RoleRead<Operand>;

/// Who a bundle places: a datum, or a copy of the block.
#[derive(Debug, Clone, Copy)]
enum Placing {
    Datum,
    Copy,
}

/// What a slid bundle's one mate seats it on.
#[derive(Debug, Clone, Copy)]
enum Onto {
    /// The block's top cap, `1` up: a plane mate.
    Cap,
    /// The reference frame's `x` axis: an axis mate.
    Axis,
}

/// **A bundle flush on the block's top cap, `1` up, slid along read
/// directions** ([`slid_onto`] the cap).
fn slid_on_the_cap(placing: Placing, slides: &[(&ReadOff, f64)]) -> Result<(), ()> {
    slid_onto(placing, Onto::Cap, slides)
}

/// **A bundle mated `onto` the block's top cap or a reference datum's
/// `x` axis, slid along read directions**: on the cap, a datum's `xy`,
/// or the block's own start cap opposed onto it; on the axis, a datum's
/// `z`, or the line of the block's first end-cap rim edge. Each slide
/// runs along `dir(frame)` of the reference datum `frame` standing at
/// the world's identity, by its value. Whether it lands (`Ok`), or
/// refuses that its read slides do not span what its mate leaves
/// (`Err`); any other outcome panics.
fn slid_onto(placing: Placing, onto: Onto, slides: &[(&ReadOff, f64)]) -> Result<(), ()> {
    let (doc, body, copy) = tilted_block(0.0, 1.0);
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, e) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(e, 0).expect("a datum defines its frame");
    let cap = fixture::plane(Operand::select(
        editor_core::BodyRead::plain(Operand::from(copy)),
        vec![fixture::fname(
            body,
            editor_core::test_support::cap_role(&doc, body, CapEnd::End, geom_core::Tol::witness()),
        )],
    ));
    let (doc, node, mate) = match placing {
        Placing::Datum => {
            let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
            let (doc, datum) =
                fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
            let own = doc.output(datum, 0).expect("a datum defines its frame");
            let mate = match onto {
                Onto::Cap => Mate {
                    on: RoleRead::through(Operand::Var(own), PoseRole::Xy),
                    to: cap.into(),
                    sensed: Some(Sensed::new(MateSense::Same)),
                },
                Onto::Axis => Mate {
                    on: RoleRead::through(Operand::Var(own), PoseRole::Z),
                    to: RoleRead::through(Operand::Var(frame), PoseRole::X),
                    sensed: Some(Sensed::new(MateSense::Same)),
                },
            };
            (doc, datum, mate)
        }
        Placing::Copy => {
            let (doc, placement) = fixture::insert(
                doc,
                fixture::stood(editor_core::BodyRead::plain(Operand::from(body))),
            );
            let mate = match onto {
                Onto::Cap => {
                    let start = Operand::select(
                        Operand::from(body),
                        vec![fixture::fname(
                            body,
                            editor_core::test_support::cap_role(
                                &doc,
                                body,
                                CapEnd::Start,
                                geom_core::Tol::witness(),
                            ),
                        )],
                    );
                    Mate {
                        on: fixture::plane(start).into(),
                        to: cap.into(),
                        sensed: Some(Sensed::new(MateSense::Opposed)),
                    }
                }
                Onto::Axis => {
                    let rim =
                        fixture::rim_edge(body, CapEnd::End, fixture::piece(&doc, body, 0, 0));
                    Mate {
                        on: fixture::axis(Operand::select(Operand::from(body), vec![rim])).into(),
                        to: RoleRead::through(Operand::Var(frame), PoseRole::X),
                        sensed: Some(Sensed::new(MateSense::Same)),
                    }
                }
            };
            (doc, placement, mate)
        }
    };
    let values: Vec<_> = slides
        .iter()
        .map(|(dir, by)| (Coord::SlideAlong(dir(frame)), len(*by)))
        .collect();
    let (doc, _) = fixture::mated(doc, node, mate, &values);
    let ev = eval(&doc);
    match outcome(&ev, node) {
        Ok(()) => Ok(()),
        Err(Some(NodeErrorKind::Mate(m)))
            if matches!(
                **m,
                MateFault::NoChart {
                    why: editor_core::NoChartWhy::ReadSlidesDoNotSpan,
                    ..
                }
            ) =>
        {
            Err(())
        }
        other => panic!("{placing:?} onto {onto:?}: lands or refuses its read slides: {other:?}"),
    }
}

/// `frame`'s `x` turned `by` about its `role` axis.
fn x_turned(frame: VarId, role: PoseRole, by: f64) -> RoleRead<Operand> {
    RoleRead::plain(Operand::Pose(Box::new(PoseDef::Spin {
        pose: RoleRead::through(Operand::Var(frame), PoseRole::X),
        about: RoleRead::through(Operand::Var(frame), role),
        by: ang(by),
    })))
}

/// `frame`'s `y`.
fn y_of(frame: VarId) -> RoleRead<Operand> {
    RoleRead::through(Operand::Var(frame), PoseRole::Y)
}

/// **A read slide is admitted on its stand-off, a length**
/// (`[placement.values]`): the slide along a direction tilted `τ` out of
/// the cap's plane stands `v·sin τ` off the mate, and lands only where
/// that is within the band's zero, `ε`; a datum and a copy of the block
/// alike. An edge flush to `ε` over 10 mm, `τ = 100ε`: a slide of
/// `0.99·ε/τ` (about 10 mm) lands, and one of 50 mm (`5ε`) refuses. A
/// tilt of `1e-3` dragged from 0: it lands while `1e-3·v ≤ ε` (`v` at 0,
/// `0.5ε/τ` and `0.99ε/τ`) and refuses past it (`1.5ε/τ`, `10ε/τ`, 1 m).
/// The other slide runs along the reference's `y`, in the plane exactly.
/// *Breaks if* "within" is levered over an arm (the bundle's, `≥ 1`, or
/// the box's): the short slides then refuse with the long, at `v = 0`
/// too.
#[test]
fn a_read_slide_is_admitted_on_its_stand_off() {
    let eps = Tol::witness().eps();
    let cases: [(f64, &[(f64, bool)]); 2] = [
        (100.0 * eps, &[(0.99 * 0.01, true), (0.05, false)]),
        (
            1e-3,
            &[
                (0.0, true),
                (0.5 * eps / 1e-3, true),
                (0.99 * eps / 1e-3, true),
                (1.5 * eps / 1e-3, false),
                (10.0 * eps / 1e-3, false),
                (1.0, false),
            ],
        ),
    ];
    for (tilt, drags) in cases {
        for &(v, lands) in drags {
            for placing in [Placing::Datum, Placing::Copy] {
                let tilted = move |f| x_turned(f, PoseRole::Y, tilt);
                let got = slid_on_the_cap(placing, &[(&tilted, v), (&y_of, 0.0)]);
                assert_eq!(
                    got.is_ok(),
                    lands,
                    "{placing:?}: a slide of {v:e} along a direction {tilt:e} out of the plane \
                     (stand-off {:e}): lands {lands}",
                    v * tilt
                );
            }
        }
    }
}

/// **Beside an axis mate a read slide's stand-off is `|v|·|d × u|`**
/// (`[placement.values]`): a datum's `z` and the line of the block's
/// rim edge, each mated onto a reference datum's `x` axis, slid along
/// that `x` turned `τ` about its `z`, so the slide stands `v·sin τ` off
/// the axis. It lands only where that is within the band's zero, `ε`:
/// at `τ = 100ε`, `0.99·ε/τ` (about 10 mm) lands and 50 mm refuses; at
/// `τ = 1e-3`, `v` of 0 and `0.99ε/τ` land, and `1.5ε/τ` and 1 m refuse.
/// *Breaks if* the axis mate's stand-off is dropped (every read slide
/// then lands beside an axis), or levered over an arm (the short slides
/// then refuse).
#[test]
fn a_read_slide_beside_an_axis_mate_is_admitted_on_its_stand_off() {
    let eps = Tol::witness().eps();
    let cases: [(f64, &[(f64, bool)]); 2] = [
        (100.0 * eps, &[(0.99 * 0.01, true), (0.05, false)]),
        (
            1e-3,
            &[
                (0.0, true),
                (0.99 * eps / 1e-3, true),
                (1.5 * eps / 1e-3, false),
                (1.0, false),
            ],
        ),
    ];
    for (tilt, drags) in cases {
        for &(v, lands) in drags {
            for placing in [Placing::Datum, Placing::Copy] {
                let tilted = move |f| x_turned(f, PoseRole::Z, tilt);
                let got = slid_onto(placing, Onto::Axis, &[(&tilted, v)]);
                assert_eq!(
                    got.is_ok(),
                    lands,
                    "{placing:?}: a slide of {v:e} along a direction {tilt:e} off the axis \
                     (stand-off {:e}): lands {lands}",
                    v * tilt
                );
            }
        }
    }
}

/// **Read slides' independence is decided over the session box at the
/// placement, a datum's and a copy's alike** (`[placement.values]`):
/// slides of `0.7` and `−0.4` along the reference's `x` and its `x` spun
/// `α` about its `z`, both in the cap's plane. The determinant, `sin α`,
/// is levered over the box read from below, its half-width `E`: at
/// `α = 3Kε/E` it is definite and both land; at `α = 0.5ε/E` it is
/// within the band's zero and both refuse.
/// *Breaks if* independence is levered over the bundle's own arm (about
/// 2 for the datum, the block's reach and more for the copy): `3Kε/E`
/// then reads `0.006Kε`, and both refuse.
#[test]
fn read_slides_independence_is_decided_over_the_box_at_the_placement() {
    let tol = Tol::witness();
    let (eps, k_eps) = (tol.eps(), tol.k() * tol.eps());
    let box_ = geom_core::tolerance::SESSION_BOX_EXTENT;
    for (alpha, lands) in [(3.0 * k_eps / box_, true), (0.5 * eps / box_, false)] {
        for placing in [Placing::Datum, Placing::Copy] {
            let x = |f| RoleRead::through(Operand::Var(f), PoseRole::X);
            let turned = move |f| x_turned(f, PoseRole::Z, alpha);
            let got = slid_on_the_cap(placing, &[(&x, 0.7), (&turned, -0.4)]);
            assert_eq!(
                got.is_ok(),
                lands,
                "{placing:?}: read slides {alpha:e} apart: lands {lands}"
            );
        }
    }
}

/// **A bundle with no mate slid along read directions**: a datum or a
/// copy of the block, its spins written `spin`, slid along a reference
/// datum's `x`, its `x` spun `α` about its `z`, and its `z`, by `0.7`,
/// `−0.4` and `0.2` as `slide` writes them. Whether it lands (`Ok`), or
/// refuses that its read slides do not span (`Err`); any other outcome
/// panics.
fn unmated_slid(
    placing: Placing,
    alpha: f64,
    spin: &dyn Fn() -> editor_core::Formula,
    slide: &dyn Fn(f64) -> editor_core::Formula,
) -> Result<(), ()> {
    let (doc, body, _) = tilted_block(0.0, 1.0);
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, e) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(e, 0).expect("a datum defines its frame");
    let (doc, node) = match placing {
        Placing::Datum => {
            let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
            fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle))
        }
        Placing::Copy => fixture::insert(
            doc,
            fixture::stood(editor_core::BodyRead::plain(Operand::from(body))),
        ),
    };
    let values = vec![
        (Coord::Spin(Some(TargetAxis::X)), spin()),
        (Coord::Spin(Some(TargetAxis::Y)), spin()),
        (Coord::Spin(Some(TargetAxis::Z)), spin()),
        (
            Coord::SlideAlong(RoleRead::through(Operand::Var(frame), PoseRole::X)),
            slide(0.7),
        ),
        (
            Coord::SlideAlong(x_turned(frame, PoseRole::Z, alpha)),
            slide(-0.4),
        ),
        (
            Coord::SlideAlong(RoleRead::through(Operand::Var(frame), PoseRole::Z)),
            slide(0.2),
        ),
    ];
    let placed = editor_core::Placed {
        mates: Vec::new(),
        values,
    };
    let (doc, _) = fixture::write_bundle(doc, node, placed.bundle());
    let ev = eval(&doc);
    match outcome(&ev, node) {
        Ok(()) => Ok(()),
        Err(Some(NodeErrorKind::Mate(m)))
            if matches!(
                **m,
                MateFault::NoChart {
                    why: editor_core::NoChartWhy::ReadSlidesDoNotSpan,
                    ..
                }
            ) =>
        {
            Err(())
        }
        other => panic!("{placing:?}: lands or refuses its read slides: {other:?}"),
    }
}

/// **A bundle with no mate decides its read slides' independence over
/// the box too**: a datum and a copy of the block, each with no mate,
/// slid along the reference's `x`, its `x` spun `α` about its `z`, and
/// its `z` ([`unmated_slid`]). Their determinant, `sin α`, is levered
/// over the box's half-width `E`, as a mated placement's is: at
/// `α = 3Kε/E` both land, and at `α = 0.5ε/E` both refuse.
/// *Breaks if* it is levered over the copy's reach and the read lines'
/// feet (zero here for the datum, the block's reach for the copy): `3Kε/E`
/// then refuses.
#[test]
fn an_unmated_placements_read_slides_are_independent_over_the_box() {
    let tol = Tol::witness();
    let (eps, k_eps) = (tol.eps(), tol.k() * tol.eps());
    let box_ = geom_core::tolerance::SESSION_BOX_EXTENT;
    for (alpha, lands) in [(3.0 * k_eps / box_, true), (0.5 * eps / box_, false)] {
        for placing in [Placing::Datum, Placing::Copy] {
            let got = unmated_slid(placing, alpha, &|| ang(0.0), &len);
            assert_eq!(
                got.is_ok(),
                lands,
                "{placing:?}: read slides {alpha:e} apart: lands {lands}"
            );
        }
    }
}

/// **The identity bundle decides its read slides' independence too**:
/// a datum and a copy of the block with no mate, every value written as
/// the constant `0` (the identity bundle, D10), slid along the
/// reference's `x`, its `x` spun `α` about its `z`, and its `z`
/// ([`unmated_slid`]). It reads as the same bundle written as the
/// numbers `0`: three apart (`α = 1`) it lands, and with two of them
/// one direction (`α = 0`) it refuses that they do not span.
/// *Breaks if* the identity bundle is folded with no band: the fold
/// panics, a bundle reading a direction folded with none.
#[test]
fn the_identity_bundle_decides_its_read_slides_as_written_zeros_do() {
    let zero = |dim| move || editor_core::Formula::zero(dim);
    for (alpha, lands) in [(1.0, true), (0.0, false)] {
        for placing in [Placing::Datum, Placing::Copy] {
            let identity = unmated_slid(
                placing,
                alpha,
                &zero(editor_core::Dimension::Angle),
                &|_| editor_core::Formula::zero(editor_core::Dimension::Length),
            );
            let numbers = unmated_slid(placing, alpha, &|| ang(0.0), &|_| len(0.0));
            assert_eq!(
                (identity.is_ok(), numbers.is_ok()),
                (lands, lands),
                "{placing:?}: read slides {alpha:e} apart, written as the constant 0 and as \
                 the number 0: lands {lands}"
            );
        }
    }
}

/// **A turn whose lever passes the rounding reach under every
/// orientation refuses as the lever's, naming no orientation**: a datum
/// flush on a block's top cap under the identity, which puts its `z` on
/// the cap's normal (no pole in sight), slid `990` along `y`, so its
/// origin stands near a corner of the session box. A cube near the
/// opposite corner is mirrored across the datum's `yz`, so the mirror
/// levers the datum's turn twice over the cube's farthest corner, about
/// `2281` from the datum's origin, and the cap's and the slide's `990`
/// each: a lever near `8522` over a chord of `2`, past the run's rounding
/// reach at `ε` 1e-12 (about `5.1e3`). The mirror refuses
/// `PastRoundingReach`, which names no orientation to write, where the
/// identity is the orientation already written. At `ε` 1e-9 and 1e-6 the
/// reach (about `5.1e6` and `5.1e9`) is past any arm an in-box reader
/// forms, so those legs guard against a regression (the mirror
/// refusing where it builds) and are not a test of the refusal.
///
/// Written `z: −z`, the datum's own mint refuses backwards, naming the
/// identity, at every `ε`: a datum's turn is a selection whose pole is
/// decided over the session box, and its readers, which alone fix the
/// lever its conditioning is decided over, do not exist at its mint.
/// The orientation it names clears its pole, and the reader then
/// refuses as above.
///
/// Near the pole the conditioning edge stays the band's, and names the
/// orientation to write
/// ([`a_mirror_across_a_far_slid_datum_plane_is_levered_over_the_plane`]).
#[test]
fn a_turn_past_the_rounding_reach_refuses_as_its_lever_naming_no_orientation() {
    let reach = Tol::witness().rounding_reach().get();
    let (height, along) = (-990.0, -990.0);
    let run = |orient: Orientation| {
        let (doc, body, copy) = tilted_block(0.0, height);
        let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
        let (doc, datum) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
        let own = doc.output(datum, 0).expect("a datum defines its frame");
        let cap = Operand::select(
            editor_core::BodyRead::plain(Operand::from(copy)),
            vec![fixture::fname(
                body,
                editor_core::test_support::cap_role(
                    &doc,
                    body,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                ),
            )],
        );
        let mate = Mate {
            on: RoleRead::through(Operand::Var(own), PoseRole::Xy),
            to: fixture::plane(cap).into(),
            sensed: Some(Sensed {
                sense: MateSense::Same,
                orient,
            }),
        };
        let (doc, _) = fixture::mated(
            doc,
            datum,
            mate,
            &[
                (Coord::Spin(None), ang(0.0)),
                (Coord::slide(TargetAxis::X), len(0.0)),
                (Coord::slide(TargetAxis::Y), len(along)),
            ],
        );
        let (doc, _, cube) = cube_at(doc, 100.0, [500.0, 500.0, 500.0]);
        let (doc, mirror) = fixture::insert(
            doc,
            Node::Mirror {
                body: Operand::from(cube).into(),
                plane: RoleRead::through(Operand::Var(own), PoseRole::Yz),
            },
        );
        (eval(&doc), datum, mirror)
    };
    // The mirror's lever: twice its cube's farthest corner from the
    // datum's origin, the slide and the cap's distance, over a chord of 2.
    let corner = ((550.0_f64).powi(2) + (550.0 - along).powi(2) + (600.0 - height).powi(2)).sqrt();
    let lever = 2.0 * (corner + along.abs() + height.abs());
    let (ev, datum, mirror) = run(Orientation::IDENTITY);
    let got = outcome(&ev, datum);
    assert!(got.is_ok(), "the datum lands: {got:?}");
    let got = outcome(&ev, mirror);
    if lever > 1.1 * reach {
        assert!(
            matches!(got, Err(Some(NodeErrorKind::Mate(f)))
                if matches!(&**f, MateFault::Unleverable { mate, refusal }
                    if mate.placement == datum
                        && matches!(**refusal, editor_core::LeverRefusal::PastRoundingReach { .. }))),
            "a lever {lever} past the reach {reach}: the mirror refuses past the rounding reach: {got:?}"
        );
    } else {
        assert!(got.is_ok(), "the mirror builds: {got:?}");
    }
    let (ev, datum, _) =
        run(Orientation::new(SignedAxis::PlusX, SignedAxis::MinusZ).expect("an orientation"));
    let got = outcome(&ev, datum);
    assert!(
        matches!(got, Err(Some(NodeErrorKind::Mate(f)))
            if matches!(**f, MateFault::Backwards { mate, write, .. }
                if mate.placement == datum && write == Orientation::IDENTITY)),
        "written z: -z, the datum's mint refuses backwards naming the identity: {got:?}"
    );
}

/// **A boss a datum stands past the session box refuses at its sweep,
/// naming the datum** (`[placement.frame]`): the datum's placement put it
/// there, so its placement is the value to edit. A world datum slid
/// `995` along `x`, and a square of side `20` drawn on it and extruded:
/// the datum lands inside the box, and the boss reaches `1015`, past the
/// box's `+x` face by `15`. *Breaks if* the profile's frame does not name
/// its datum (then the refusal names no placement to open), or the
/// finding does not say which face.
#[test]
fn a_boss_a_datum_stands_past_the_box_refuses_naming_the_datum() {
    let doc = ProfileDoc::empty_derived("datum_carriage_far", Tol::witness());
    let values = vec![
        (Coord::Spin(Some(TargetAxis::X)), ang(0.0)),
        (Coord::Spin(Some(TargetAxis::Y)), ang(0.0)),
        (Coord::Spin(Some(TargetAxis::Z)), ang(0.0)),
        (Coord::slide(TargetAxis::X), len(995.0)),
        (Coord::slide(TargetAxis::Y), len(0.0)),
        (Coord::slide(TargetAxis::Z), len(0.0)),
    ];
    let bundle = editor_core::Placed::of(&doc, Vec::new(), values).bundle();
    let (doc, datum) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let (doc, _, boss) = boss_on(doc, datum, 20.0);
    let ev = eval(&doc);
    assert!(
        outcome(&ev, datum).is_ok(),
        "the datum lands: {:?}",
        outcome(&ev, datum)
    );
    let got = outcome(&ev, boss);
    let Err(Some(NodeErrorKind::PastSessionBox {
        stood: editor_core::StoodBy::ProfileFrame { datum: Some(at) },
        found: topo::BoxFinding::Outside(walls),
    })) = got
    else {
        panic!("the boss refuses at its frame, naming the datum: {got:?}")
    };
    assert_eq!(*at, datum, "the datum the profile is drawn on");
    let read: Vec<_> = walls
        .iter()
        .map(|p| (p.wall, p.margin.readable_below_zero().to_string()))
        .collect();
    assert!(
        matches!(&read[..], [(wall, by)] if *wall == topo::BoxWall::ALL[0]
            && by.parse::<f64>().is_ok_and(|m| (m - 15.0).abs() < 1e-6)),
        "past the +x face by 15 m: {read:?}"
    );
}
