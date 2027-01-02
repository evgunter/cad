//! **The sweeps run on the verb substrate, the profile's own radius
//! reaches the walls they mint, and a document's crossing cyl×cyl pair
//! reads as its kernel-built twin's.**
//!
//! Three claims, three groups of rows, in that order.
//!
//! # 1. Nothing observable moved (the SEAT-4/5 method)
//!
//! `Node::Extrude` and `Node::Revolve` build a `verbs::Extrude` and a
//! `verbs::Revolve`, run each through its profile door and name the
//! bundle it hands back. The wire format is pinned by a byte-identical
//! round trip over a document carrying both sweeps, and each
//! sweep-carrying corpus document's evaluation is pinned to a committed
//! digest that says WHICH document moved.
//!
//! # 2. The profile's radius, at the walls and in the key
//!
//! An extruded circle's wall is a cylinder whose stored radius is that
//! circle's, a revolved circle's wall is a torus whose minor radius is,
//! and a chain's arc steps each draw their own wall at their own
//! radius. The expression a profile's carrier radius is spelled in is
//! an input to the profile's content key, so a re-spelling never shares
//! a memo entry with its old spelling.
//!
//! # 3. The germ, end to end from a document
//!
//! Two extruded circles at one declared `r`, spun off the section's
//! nodes, unioned: the union records the radii decided equal, exactly
//! as the kernel-direct twin at bit-identical radii does — the margins
//! decide the radii equal, and no recipe channel enters the decision.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::corpus;
use crate::fixture;

use corpus::{body_of, eval, failures};
use editor_core::{
    Dimension, DocEdit, DocumentId, EvalOptions, Evaluation, Formula, FreeVar, LoopEntry,
    LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget,
    RecipeNodeId, SlotId, StepArg, VarName, persist,
};
use fixture::digest::digest;
use fixture::{ang, insert, len, revolve_about, scl, square, step, tol};
use geom_core::{Affine3, Point2, Point3, Vec3};
use topo::{Body, FaceKey};

/// The declared radius every document below draws its circles at,
/// meters (dyadic).
const R: f64 = 1.0;
/// The second declared radius (dyadic).
const Q: f64 = 0.25;
/// The extrusion half-height (dyadic).
const H: f64 = 1.2;
/// The spin that takes both seams off the nodes — the germ fixture's
/// own angle (`sweep`'s `verbs_germarms2`).
const PHI: f64 = PI / 4.0;

fn param(name: &'static str) -> Formula {
    Formula::named(VarName::from_static(name), Dimension::Length)
}

/// A document declaring `r`.
fn doc_with_r(name: &'static str) -> ProfileDoc {
    let doc = ProfileDoc::empty(DocumentId::derive(name), tol());
    step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("r"),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, R)),
        },
    )
    .0
}

/// A cylinder about `z` of radius `radius`, `z ∈ [0, 2H]` in its own
/// coordinates — the document spelling of the germ fixture's `cyl`,
/// which a placement slides down `H`.
fn cylinder(doc: ProfileDoc, radius: Formula) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Circle {
                    centre: [len(0.0), len(0.0)].into(),
                    radius,
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(2.0 * H),
            slide: editor_core::straight(),
        },
    )
}

/// A rotation about `axis` through the origin by `angle`.
fn turn(axis: [f64; 3], angle: f64) -> geom_core::RigidMotion<f64> {
    editor_core::rotate_then_translate(axis, angle, [0.0; 3], fixture::band())
        .expect("a literal axis")
}

// ------------------------------------------------------------------
// 1. Nothing observable moved
// ------------------------------------------------------------------

/// The two-sweep fixture: the document and the two sweep nodes' ids.
struct BothSweeps {
    doc: ProfileDoc,
    sweeps: [RecipeNodeId; 2],
}

/// **One document carrying both sweep nodes**: a square extruded, and a
/// square revolved about an axis written in its own frame — so a single
/// file exercises both wire spellings and both lowering paths.
fn both_sweeps() -> BothSweeps {
    let mut r = corpus::Recorder::new();
    let square_loop = LoopProgram::polygon(square(0.0, 0.0, 0.5)).unwrap();
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![square_loop.into()],
        ids: Vec::new(),
        on: None,
    }));
    let extruded = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    });
    // The revolve's own profile: a square clear of the axis, drawn on
    // its own frame, spun about an axis written in that same frame.
    let rev_profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon(square(0.0, -2.0, 0.5)).unwrap().into()],
        ids: Vec::new(),
        on: None,
    }));
    let revolved = r.insert(revolve_about(
        rev_profile,
        (0.0, 0.0),
        crate::fixture::along_x(),
        ang(PI / 2.0),
    ));
    BothSweeps {
        doc: r.doc,
        sweeps: [extruded, revolved],
    }
}

/// **The wire format is untouched**: save → load → save reproduces the
/// bytes exactly, for a document carrying an extrude and a revolve.
///
/// Byte equality is the whole assertion. A schema bump, a field rename,
/// a reordered payload or a changed number format each break it, and
/// none of them would be visible in an evaluation digest.
#[test]
fn an_extrude_and_revolve_document_round_trips_byte_identical() {
    let fixture = both_sweeps();
    let first = persist::save(&fixture.doc, tol()).expect("the document saves");
    let loaded = persist::load(&first, tol()).expect("its own bytes load back");
    assert!(
        loaded.bit_eq(&fixture.doc),
        "the loaded document is not bit-identical to the authored one"
    );
    let second = persist::save(&loaded, tol()).expect("the loaded document re-saves");
    assert_eq!(
        first, second,
        "an extrude+revolve document does not round-trip byte-identically"
    );
}

/// **Both sweep nodes evaluate**, in one document, through the one
/// generic lowering, each with a full name table under its own id.
#[test]
fn both_sweeps_evaluate_in_one_document() {
    let fixture = both_sweeps();
    let ev = eval::<f64>(&fixture.doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "the two-sweep document failed: {bad:?}");
    for id in fixture.sweeps {
        let table = ev.table_at(id).expect("the sweep node produced a value");
        assert!(
            table.iter().count() > 0,
            "node {id:?} produced an empty name table"
        );
    }
}

/// **The sweep-carrying corpus documents' evaluations are
/// bit-identical**, body and name table, one committed number each
/// (`fixture::digest::digest`, the one feed every verb suite shares).
///
/// The registry is FULL of extrudes — every solid in it starts as one —
/// so this is the widest differential the verb migration has had. The
/// five rows are chosen to cover the shapes the lowering can differ on:
/// `die` and `corner_table` are polygon extrudes, `cut_cylinder` and
/// `boss_union` carry the two carrier loop forms (`circle` and
/// `circle_split`), and `kitchen_sink` is the registry's revolve.
///
/// The digest feeds each body's key-free reading (its faces' senses,
/// carriers and loops, its edges' curves and descriptions, its points'
/// bits) and each name table, name by name with the cell it denotes
/// (`fixture::digest`'s module docs), so a renamed field or a moved bit
/// moves it. They are goldens in the ordinary sense — when one moves
/// the question is whether the new behaviour is right, never how to
/// restore the old number.
///
/// `cut_cylinder`'s and `kitchen_sink`'s numbers are the ones
/// `seat8_split_lowering` pins: one feed, one number per document.
///
/// The feed takes no arena key and no mint id (`fixture::digest`'s
/// module docs), so a row moves only when a body, a value or the cell a
/// name denotes does. A row that moves is re-cut when the move is
/// explained and right, and the PR that re-cuts it says what moved and
/// why. A row whose body moved with no one judging the new body is
/// PINNED at what main reads and named below with the row that owes the
/// judgment: the pin holds it still so the next move reds, and says
/// nothing about the body being right.
///
/// Each document of
/// [`the_sweep_documents_evaluate_to_their_committed_digests`]:
/// - `die` and `corner_table`: judged;
/// - `boss_union`: judged, but for its move at PR 8072, pinned unjudged on
///   `work/germ/the-seat-digests-of-four-documents-moved-at-8072-and-are-pinned-unjudged.md`;
/// - `cut_cylinder`: pinned, unjudged, on that row and on
///   `work/curve/cut-cylinders-seat-digest-moved-again-at-9159-and-is-pinned-unjudged.md`
///   and
///   `work/oneround/the-seat-digests-of-die-chamfer-and-cut-cylinder-moved-at-9006-and-are-pinned-unjudged.md`;
/// - `kitchen_sink`: judged against its closed forms by
///   [`the_kitchen_sinks_product_is_its_closed_form`].
///
/// RE-PINNED when a cap's name came to say its region (`Cap(end,
/// region)`): with the region left out of the names and of the mint's
/// preimage, this gives the value it held before, at every ε row, so
/// nothing else moved.
#[test]
fn the_sweep_documents_evaluate_to_their_committed_digests() {
    let rows: [(&str, u64); 5] = [
        // Re-pinned: a cut and a blend pass on the names of what they keep
        // (N1), so its tables spell and order them otherwise; no body moved.
        ("die", 0x0480_c5e2_ea79_ec63),
        ("corner_table", 0x4712_862f_e527_5f21),
        // This and the one below: pinned unjudged, on the rows the doc lists.
        // Re-cut at PR 10682 (a split pairs its crossings face by face): the
        // section's chords take the section as the pairing read it, so its
        // edges read the cutting plane from its other side. No vertex, face or
        // count moved; only the section curves' statements and the plane
        // record they cite (on cut_cylinder the ellipse is stated the other
        // way round, its ends' bits unchanged).
        ("cut_cylinder", 0xb66e_5ddc_f1a2_6609),
        ("boss_union", 0x7e13_df94_66a6_b40d),
        // Re-cut at PR 10682, as cut_cylinder above, and at PR 10868: the
        // revolve's four lines between a cap and a round wall state the row
        // that the two share, where they stored a witness.
        // Re-cut when a turn's diagonal came to name its cosine once
        // (`Mat3::rodrigues`): eight vertices of the quarter turn moved, by at
        // most 1e-16 m.
        ("kitchen_sink", 0x5571_d6d0_26e9_9d21),
    ];
    let mut moved: Vec<String> = Vec::new();
    for (name, want) in rows {
        let doc = corpus::documents()
            .into_iter()
            .find(|d| d.name == name)
            .expect("the document is registered");
        let ev = eval::<f64>(&doc.doc);
        let bad = failures(&ev);
        assert!(bad.is_empty(), "{name} failed to evaluate: {bad:?}");
        let got = digest(&ev);
        println!("seat7 {name}: {got:#018x}");
        if got != want {
            moved.push(format!("{name}: {got:#018x} (want {want:#018x})"));
        }
    }
    assert!(
        moved.is_empty(),
        "these documents' evaluations moved — body or name table:\n{}",
        moved.join("\n")
    );
}

/// **`kitchen_sink`'s product is the solid its recipe says**: seven
/// blocks and a quarter ring, each with the corners, the walls, the area
/// and the volume its numbers give.
///
/// In the world: the lone 1 × 1 × 0.375 block and its half turn about
/// the vertical line through (-2, 0), their tops on the ground; the two
/// halves, cut at 0.625, of the 1.5 × 1 × 1.25 union of two flush
/// blocks; three copies of that union turned a sixth of a turn about its
/// corner, that corner at (0, 4), (3, 4) and (6, 4); and the 1 × 1
/// square turned a quarter turn at radii 1 to 2 about that vertical
/// line.
#[test]
fn the_kitchen_sinks_product_is_its_closed_form() {
    // Every corner is within a few of its own last places.
    const ROUND: f64 = 1e-14;
    let sink = corpus::sink::document();
    let ev = eval::<f64>(&sink.doc);
    let body = fixture::product_in_world(&sink.doc, &ev, tol()).expect("the product gathers");

    let prism = |corner: [f64; 2], turn: f64, size: [f64; 2], z: [f64; 2]| {
        let (s, c) = turn.sin_cos();
        [[0.0, 0.0], [size[0], 0.0], size, [0.0, size[1]]].map(|[x, y]| {
            z.map(|z| Point3::new(corner[0] + c * x - s * y, corner[1] + s * x + c * y, z))
        })
    };
    let ground = [-0.375, 0.0];
    let union = [1.5, 1.0];
    let mut pieces = vec![
        prism([0.0, 0.0], 0.0, [1.0, 1.0], ground),
        prism([-4.0, 0.0], PI, [1.0, 1.0], ground),
        prism([0.0, 0.0], 0.0, union, [0.0, 0.625]),
        prism([0.0, 0.0], 0.0, union, [0.625, 1.25]),
    ];
    pieces.extend([0.0, 3.0, 6.0].map(|x| prism([x, 4.0], PI / 3.0, union, [0.0, 1.25])));
    pieces.push(
        [[-1.0, 0.0], [0.0, 0.0], [-2.0, 2.0], [-2.0, 1.0]]
            .map(|[x, y]| [0.0, 1.0].map(|z| Point3::new(x, y, z))),
    );
    let mut corners: Vec<Point3<f64>> = pieces.into_iter().flatten().flatten().collect();
    assert_eq!(body.vertices().count(), corners.len(), "the corners");
    for (v, _) in body.vertices() {
        let p = fixture::point(&body, v);
        let at = corners
            .iter()
            .position(|q| (*q - p).norm() <= ROUND)
            .unwrap_or_else(|| panic!("no piece has a corner left at {p:?}"));
        corners.swap_remove(at);
    }

    let mut rings: Vec<f64> = cylinder_walls(&body).into_iter().map(|(_, r)| r).collect();
    rings.sort_by(f64::total_cmp);
    assert_eq!(rings, [1.0, 2.0], "the ring's two round walls");
    let faces = topo::query::all_faces(&body);
    let flat = faces
        .iter()
        .filter(|&&f| topo::query::face_surface_kind(&body, f) == Some(geom::SurfaceKind::Plane))
        .count();
    assert_eq!((faces.len(), flat), (48, 46), "six walls to a piece");
    for f in faces {
        let wall = body.face_surface(f).expect("a face has a surface");
        let round = fixture::face_vertices(&body, f);
        assert_eq!(round.len(), 4, "each wall has four corners");
        for v in round {
            let off = geom_brep::implicit::implicit_residual(wall, fixture::point(&body, v));
            assert!(off.abs() <= ROUND, "a corner {off} off its wall {wall:?}");
        }
    }

    let measured = topo::mass_properties(
        &topo::test_support::finished("the kitchen sink", body, tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("the product measures")
    .enclosure;
    let ring = 3.0 * PI / 4.0;
    for (what, got, pad, want) in [
        (
            "volume",
            measured.volume,
            measured.volume_pad,
            2.0 * 0.375 + 4.0 * 1.875 + ring,
        ),
        (
            "area",
            measured.surface_area,
            measured.area_pad,
            2.0 * 3.5 + 2.0 * 6.125 + 3.0 * 9.25 + 2.0 + 4.0 * ring,
        ),
    ] {
        assert!(
            (got - want).abs() <= pad + 1e-12 * want,
            "{what} {got} (pad {pad}), and not {want}"
        );
    }
}

// ------------------------------------------------------------------
// 2. The profile's radius, at the walls and in the key
// ------------------------------------------------------------------

/// A profile of `loops`, extruded — returns the doc, the profile node
/// and the swept body node.
fn extruded(
    doc: ProfileDoc,
    loops: Vec<LoopEntry<Formula>>,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(2.0 * H),
            slide: editor_core::straight(),
        },
    );
    (doc, profile, body)
}

/// A circle at the origin of the given radius expression.
fn circle_loop(radius: Formula) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [len(0.0), len(0.0)].into(),
        radius,
    }
}

/// Every cylindrical face of `body`, with the radius its carrier
/// stores.
fn cylinder_walls(body: &Body<f64>) -> Vec<(FaceKey, f64)> {
    topo::query::all_faces(body)
        .into_iter()
        .filter_map(|f| {
            let s = body.face_surface(f).ok()?;
            match s {
                geom::Surface::Cylinder { radius, .. } => Some((f, radius.get())),
                _ => None,
            }
        })
        .collect()
}

/// **A revolve whose profile has an ON-AXIS edge mints no wall for
/// it**, and the arc's wall is a torus at the arc's own radius.
///
/// A segment lying on the axis of revolution sweeps nothing: the record
/// exports `None` at its position, and the positions after it are still
/// their own segments' walls. The chain puts the on-axis edge FIRST, so
/// a reader that closed that hole would displace the whole rest of the
/// loop.
#[test]
fn a_revolve_over_an_on_axis_edge_mints_no_wall_for_it() {
    let doc = doc_with_r("seat7-revolve-on-axis");
    // Negative y is the door's half-plane about the +x axis, and the
    // first leg runs ALONG that axis from the origin.
    let mut steps = vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(0.0),
        },
        ProgramStep::Line(len(4.0)),
        ProgramStep::Toward {
            dx: scl(0.0),
            dy: scl(-1.0),
        },
        ProgramStep::Line(len(2.0)),
    ];
    steps.extend(tangent_arc(param("r"), profile::ArcSide::Right));
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, solid) = insert(
        doc,
        revolve_about(
            profile,
            (0.0, 0.0),
            crate::fixture::along_x(),
            ang(2.0 * PI),
        ),
    );
    let ev = eval::<f64>(&doc);
    let bad = failures(&ev);
    assert!(
        bad.is_empty(),
        "on-axis revolve document:\n{}",
        bad.join("\n")
    );
    let editor_core::ValuePayload::Profile(pv) =
        &ev.value(profile).expect("the profile evaluates").payload
    else {
        panic!("the profile node carries a profile");
    };
    assert_eq!(
        pv.edge_radii[0].len(),
        4,
        "the chain replays to four segments, one of them the on-axis leg"
    );
    // A full revolution builds each wall as one face, so the three
    // segments that mint a wall are three faces; a degenerate wall from
    // the on-axis edge would be more.
    let body = body_of(&ev, solid);
    assert_eq!(
        topo::query::all_faces(&body).len(),
        3,
        "three of the four segments minted a wall, one face each"
    );
    let mut tori = 0;
    for face in topo::query::all_faces(&body) {
        let carrier = body.face_surface(face).expect("a live face on a carrier");
        if let geom::Surface::Torus { ring, .. } = carrier {
            let minor_radius = ring.minor_radius();
            assert!(
                (minor_radius - R).abs() < 1e-9,
                "{face:?}: the arc's wall has minor radius {minor_radius}, not the arc's {R}"
            );
            tori += 1;
        }
    }
    assert!(
        tori > 0,
        "the fixture's arc minted a wall at all, or the row above is vacuous"
    );
}

/// **The memo never serves a sweep under a spelling the document no
/// longer holds.**
///
/// A and B extrude circles at `r`; then A's profile radius is
/// re-spelled as the literal of the same value. The geometry is
/// bit-identical, so a key over resolved values alone would hand A's
/// profile straight back out of the memo as the `r` spelling — and when
/// `r` then moves, A would follow it. The profile's key moves at the
/// re-spelling, and after the move A stays at the literal's radius
/// while B re-runs at the new one.
#[test]
fn the_memo_never_serves_a_sweep_a_stale_spelling() {
    let doc = doc_with_r("seat7-memo");
    let (doc, profile_a, a) = extruded(doc, vec![circle_loop(param("r")).into()]);
    let (doc, _, b) = extruded(doc, vec![circle_loop(param("r")).into()]);
    let ev1 = fixture::run_after(&doc, None, &EvalOptions::default());
    assert!(failures(&ev1).is_empty(), "{:?}", failures(&ev1));

    // A's carrier radius becomes the LITERAL of the same value.
    let (doc, _) = step(
        doc,
        DocEdit::SetParam {
            node: profile_a,
            slot: SlotId::Profile {
                loop_: 0,
                step: 0,
                arg: StepArg::Radius,
            },
            value: len(R).into(),
            fresh: Vec::new(),
        },
    );
    let ev2 = fixture::run_after(&doc, Some(&ev1), &EvalOptions::default());
    assert!(failures(&ev2).is_empty(), "{:?}", failures(&ev2));
    assert!(
        ev2.reused > 0,
        "B's half of the document is memo-served, or the row proves nothing about the memo"
    );
    assert_ne!(
        key_of(&ev1, profile_a),
        key_of(&ev2, profile_a),
        "a carrier radius re-spelled value-preservingly must not share a memo entry \
         with its old spelling"
    );

    // Now move `r`. B re-runs at the new radius; A stays at the literal's.
    let (doc, _) = step(
        doc,
        DocEdit::DefineVar {
            var: VarName::from_static("r").into(),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, 2.0 * R)),
            fresh: Vec::new(),
        },
    );
    let ev3 = fixture::run_after(&doc, Some(&ev2), &EvalOptions::default());
    assert!(failures(&ev3).is_empty(), "{:?}", failures(&ev3));
    let ra = cylinder_walls(&(body_of(&ev3, a)))[0].1;
    let rb = cylinder_walls(&(body_of(&ev3, b)))[0].1;
    assert_eq!(
        ra, R,
        "A is the literal {R}; let minor_radius = ring.minor_radius(); a memo-served A would follow `r`"
    );
    assert_eq!(rb, 2.0 * R, "B is `r`, which moved to {}", 2.0 * R);
}

// ------------------------------------------------------------------
// 2b. A CHAIN loop's per-step arc radii
//
// A carrier loop is drawn at one radius; a chain's arc steps each carry
// their own, so two walls of ONE loop can stand at two radii.
// ------------------------------------------------------------------

/// One quarter-turn arc at `r`, departing along the incoming tangent.
///
/// The `Sweep` mode is the endpoint-FREE arc leg — the arc analog of
/// `line(len)` — so it needs a bound departure direction and
/// `ProgramStep::Tangent` is what binds one from the incoming tangent.
/// Neither of those two steps emits a segment; the arc emits exactly
/// one.
fn tangent_arc(r: Formula, side: profile::ArcSide) -> [ProgramStep<Formula>; 2] {
    [
        ProgramStep::Tangent,
        ProgramStep::ArcTo(ProgramArcData::Sweep {
            r,
            side,
            angle: ang(PI / 2.0),
        }),
    ]
}

/// A chain heading `+x` from the origin, straight for `4`, then one
/// quarter-turn arc at `r`, then straight back to the start: three
/// segments, of which the arc's wall is the one cylinder.
fn one_arc_chain(r: Formula) -> LoopProgram<Formula> {
    let mut steps = vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(0.0),
        },
        ProgramStep::Line(len(4.0)),
    ];
    steps.extend(tangent_arc(r, profile::ArcSide::Left));
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    LoopProgram::Chain(steps)
}

/// The step [`one_arc_chain`]'s arc sits at — the address a re-spelling
/// edit writes through.
const ARC_STEP: u32 = 4;

/// The same chain with a SECOND quarter-turn arc at `r2`, after two
/// more units of straight: five segments, two of them arcs.
///
/// `side` turns the whole chain: `Left` authors it counterclockwise and
/// canonicalization leaves the segment numbering alone, `Right` authors
/// the mirror image and canonicalization REVERSES it, so canonical
/// segment `k` is a different edge from program segment `k`.
fn two_arc_chain(r1: Formula, r2: Formula, side: profile::ArcSide) -> LoopProgram<Formula> {
    let mut steps = vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(0.0),
        },
        ProgramStep::Line(len(4.0)),
    ];
    steps.extend(tangent_arc(r1, side));
    steps.push(ProgramStep::Tangent);
    steps.push(ProgramStep::Line(len(2.0)));
    steps.extend(tangent_arc(r2, side));
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    LoopProgram::Chain(steps)
}

/// The profile node's content key, out of one evaluation.
fn key_of(ev: &Evaluation<f64>, node: RecipeNodeId) -> editor_core::eval::ContentKey {
    ev.value(node).expect("the profile evaluates").content_key
}

/// **A chain arc's radius SPELLING is an input to the profile's content
/// key.**
///
/// Re-spell the arc's radius as the LITERAL of the same value: the
/// geometry is bit-identical, so a key over resolved values alone would
/// serve this profile — and the extrude above it — straight back out of
/// the memo under the old spelling. The key moves, the rest of the
/// document is memo-served, and the wall stands where it stood.
///
/// (The spelling pair is param → literal, not two unit spellings of one
/// number: display units never enter the key by ratified design (D7,
/// `switch_program_key::display_units_never_enter_the_key`), so
/// `10 mm` → `0.01 m` is the same expression and moves nothing.)
#[test]
fn a_chain_arcs_radius_spelling_moves_the_profiles_key() {
    let doc = doc_with_r("seat7-chain-arc");
    let (doc, profile_a, a) = extruded(doc, vec![one_arc_chain(param("r")).into()]);
    let (doc, _, peg) = extruded(doc, vec![circle_loop(param("r")).into()]);
    let ev1 = fixture::run_after(&doc, None, &EvalOptions::default());
    assert!(failures(&ev1).is_empty(), "{:?}", failures(&ev1));
    let walls = cylinder_walls(&(body_of(&ev1, a)));
    assert_eq!(
        walls.len(),
        1,
        "the chain has exactly one arc, so exactly one cylindrical wall"
    );
    assert_eq!(walls[0].1, R, "the arc wall is the one drawn at `r`");

    // The arc's radius becomes the LITERAL of the same value.
    let (doc, _) = step(
        doc,
        DocEdit::SetParam {
            node: profile_a,
            slot: SlotId::Profile {
                loop_: 0,
                step: ARC_STEP,
                arg: StepArg::CarrierRadius,
            },
            value: len(R).into(),
            fresh: Vec::new(),
        },
    );
    let ev2 = fixture::run_after(&doc, Some(&ev1), &EvalOptions::default());
    assert!(failures(&ev2).is_empty(), "{:?}", failures(&ev2));
    assert_ne!(
        key_of(&ev1, profile_a),
        key_of(&ev2, profile_a),
        "a chain radius re-spelled value-preservingly must not share a memo entry with \
         its old spelling"
    );
    assert!(
        ev2.reused > 0,
        "the peg's half of the document is memo-served, or the row proves nothing about \
         the memo"
    );
    assert_eq!(
        format!("{:?}", body_of(&ev2, peg)),
        format!("{:?}", body_of(&ev1, peg)),
        "the memo-served peg is the peg"
    );
    let walls = cylinder_walls(&(body_of(&ev2, a)));
    assert_eq!(
        walls.len(),
        1,
        "the re-spelled chain still has one arc wall"
    );
    assert_eq!(walls[0].1, R, "the literal is the value `r` held");
}

/// **Two arcs of one chain mint their walls at their own steps'
/// radii.**
///
/// The mutant this reds is a lowering that draws every arc of a loop
/// at the loop's FIRST arc radius — the shape a carrier form's
/// one-radius-per-loop rule invites, and one no single-arc row sees.
#[test]
fn each_arc_of_a_chain_mints_its_wall_at_its_own_steps_radius() {
    assert_two_arcs_at_their_own_radii("seat7-chain-two-arcs", profile::ArcSide::Left, false);
}

/// **The same claim on a chain canonicalization REVERSED**, where
/// canonical segment `k` is not program segment `k`.
#[test]
fn each_arc_of_a_reversed_chain_mints_its_wall_at_its_own_steps_radius() {
    assert_two_arcs_at_their_own_radii("seat7-chain-two-arcs-cw", profile::ArcSide::Right, true);
}

/// The shared body of the two rows above: a two-arc chain at `r` and
/// `q`, whose walls stand one at each radius.
fn assert_two_arcs_at_their_own_radii(
    id: &'static str,
    side: profile::ArcSide,
    want_reversed: bool,
) {
    let doc = doc_with_r(id);
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("q"),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, Q)),
        },
    );
    let (doc, profile_node, chain) = extruded(
        doc,
        vec![two_arc_chain(param("r"), param("q"), side).into()],
    );
    let ev = eval::<f64>(&doc);
    let bad = failures(&ev);
    assert!(
        bad.is_empty(),
        "two-arc chain document:\n{}",
        bad.join("\n")
    );
    // The fixture's own premise: a row written to be the reversed case
    // and silently canonicalized to the identity one proves nothing.
    let editor_core::ValuePayload::Profile(pv) = &ev
        .value(profile_node)
        .expect("the profile evaluates")
        .payload
    else {
        panic!("{id}: the profile node carries a profile");
    };
    assert_eq!(
        pv.naming.loops[0].reversed,
        want_reversed,
        "{id}: the fixture is written to be the {} case",
        if want_reversed {
            "reversed"
        } else {
            "identity"
        }
    );
    let mut radii: Vec<f64> = cylinder_walls(&(body_of(&ev, chain)))
        .into_iter()
        .map(|(_, r)| r)
        .collect();
    radii.sort_by(f64::total_cmp);
    // A chain arc's carrier radius reaches the wall through the replay's
    // own construction, so it is `R` and `Q` to within a rounding step
    // and not to the bit.
    assert_eq!(radii.len(), 2, "{id}: two arc steps, two cylindrical walls");
    assert!(
        (radii[0] - Q).abs() < 1e-9 && (radii[1] - R).abs() < 1e-9,
        "{id}: the walls stand at {radii:?}, not one at q = {Q} and one at r = {R}"
    );
}

// ------------------------------------------------------------------
// 3. The germ, end to end
// ------------------------------------------------------------------

/// The kernel-direct twin of [`cylinder`]: the same profile, the same
/// extrude, at the same radius — and no recipe layer above them.
fn raw_cylinder(r: f64, h: f64) -> Body<f64> {
    let lp = profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap();
    let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, -h));
    let sketch = profile::Profile::new(plane, vec![lp.into()])
        .validate(tol())
        .unwrap();
    sweep::extrude(
        &sketch,
        sweep::Extrusion::straight(2.0 * h, sweep::ExtrudeSide::Along),
        tol(),
    )
    .unwrap()
    .body
    .into_body()
}

/// A kernel-direct rigid spin, for the twin.
fn raw_spin(b: &Body<f64>, axis: Vec3<f64>, angle: f64) -> Body<f64> {
    topo::transform_rigid(
        b,
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), axis, angle),
            tol(),
        ),
    )
    .unwrap()
}

/// Whether a union's recorded coincidences decide the two walls' radii
/// equal at the crossing-cylinder site: the row the node lane is
/// decided from.
fn decides_equal_radii<'c>(
    mut rows: impl Iterator<Item = (&'c topo::Relation, &'c topo::DecisionSite)>,
) -> bool {
    rows.any(|(relation, site)| {
        *relation == topo::Relation::SameRadius && *site == topo::DecisionSite::CrossingCylinders
    })
}

/// **THE END-TO-END ROW**: one declared radius parameter, two extruded
/// circles, one boolean — and the germ decides the radii equal, as it
/// does for the kernel-built twin at bit-identical radii.
///
/// The pose is the germ fixture's seams-off one (`sweep`'s
/// `verbs_germarms2`): each operand is spun about its OWN axis — a
/// motion a cylinder of revolution is invariant under, which moves the
/// charts and not the surfaces — so each of the section's nodes lies
/// inside a face of both walls.
///
/// The union BUILDS: the equal-radius intersecting-axes locus is two
/// ellipses crossing at two nodes, each minted as a ring in both walls.
/// The equal radii are a recorded coincidence, so the row reads that
/// decision off both unions and holds their volumes to each other.
#[test]
fn one_declared_radius_decides_equal_radii_at_the_germ_as_its_kernel_twin_does() {
    let doc = doc_with_r("seat7-germ");
    let (doc, a) = cylinder(doc, param("r"));
    let (doc, b) = cylinder(doc, param("r"));
    // Each copy placed in A's coordinates, centred on the origin: B's
    // axis becomes +y; then each is spun about its own axis to take the
    // seams off the nodes.
    let down = editor_core::test_support::shift([0.0, 0.0, -H]);
    let (doc, a_copy) = fixture::against(
        doc,
        a,
        a,
        &turn([0.0, 0.0, 1.0], PHI).compose(down).unwrap(),
    );
    let (doc, b) = fixture::against(
        doc,
        a,
        b,
        &turn([0.0, 1.0, 0.0], PHI)
            .compose(turn([1.0, 0.0, 0.0], PI / 2.0))
            .unwrap()
            .compose(down)
            .unwrap(),
    );
    let a = a_copy;
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let ev = eval::<f64>(&doc);
    let value = ev.value(union).expect("the union builds");
    assert!(
        decides_equal_radii(value.coincidences.iter().map(|c| (&c.relation, &c.site))),
        "one declared parameter's two walls must decide equal radii: {:?}",
        value.coincidences
    );
    let from_document = topo::test_support::pinned_volume(
        "the measured body",
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(&(body_of(&ev, union))),
            tol(),
        ),
        tol(),
    )
    .volume;

    let raw_a = raw_spin(&raw_cylinder(R, H), Vec3::new(0.0, 0.0, 1.0), PHI);
    let raw_b = raw_spin(
        &raw_spin(&raw_cylinder(R, H), Vec3::new(1.0, 0.0, 0.0), PI / 2.0),
        Vec3::new(0.0, 1.0, 0.0),
        PHI,
    );
    let raw_a = topo::test_support::finished("the raw spun cylinder A", raw_a, tol());
    let raw_b = topo::test_support::finished("the raw spun cylinder B", raw_b, tol());
    let raw = match topo::union(&raw_a, &raw_b, tol()) {
        Ok(topo::BooleanResult::Body(b)) => b,
        other => panic!("the kernel-built twin builds: {other:?}"),
    };
    assert!(
        decides_equal_radii(raw.coincidences.iter().map(|c| (&c.relation, &c.site))),
        "the kernel-built twin at bit-identical radii decides equal radii too"
    );
    let raw_volume =
        topo::test_support::pinned_volume("the measured body", &raw.body, tol()).volume;
    assert!(
        (from_document - raw_volume).abs() < 1e-9,
        "the document's union {from_document} against its kernel twin's {raw_volume}"
    );
}
