//! **Two flat faces are parallel over the second one** (ERROR-DESIGN E3):
//! the spread of its points' heights off the first one's plane is decided
//! zero, with no floor and no fixed length.
//!
//! A small part's small tilt reads parallel, because it is priced across
//! the face it actually spans; a large tilt does not; and a tilt that only
//! the face's extent can decide is decided, which is what tells the spread
//! from a tilt priced at the faces' separation.
//!
//! Everything goes through the public doors: `Profile`, `Place`,
//! `Extrude`, the selection door for the faces, and a `Measure` node
//! carrying `Distance`. Nothing here reaches into `eval::measure`, and
//! no row asserts a margin — they assert what a CONSUMER sees, which is
//! a number or a typed refusal.
//!
//! # Why the tilts are derived from the run's epsilon, not written down
//!
//! Every claim here is a claim about which side of the BAND a levered
//! margin `sin(theta) * L` falls on, and the band is `[eps, K*eps]` — a
//! run-time global (`CAD_TOLERANCE_EPS`, read through `Tol::eps` and
//! `Tol::k`), with the same binary at every value. A fixed angle
//! therefore states its row at ONE epsilon only: the first version of
//! this file wrote `1e-8 rad`, which is true at the default 1e-9 and
//! false at 1e-12, where a 1e-8 rad tilt across 20 mm is no longer a
//! coincidence. Hosted CI draws one epsilon per run, so a row written
//! that way is red on some draws and green on others for a reason that
//! has nothing to do with the lever.
//!
//! So each row solves for its own angle against this run's band, over the
//! extent of the face it is read over, [`arm_of`].
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use editor_core::AuthoredNode;

use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, CapEnd, DocEdit, DocumentId, EntityKind, EvalOptions, Evaluation, LoopProgram,
    MeasurePrimitive, NamePat, Node, ProfileDoc, ProfileProgram, RecipeNodeId, SegPat, SegTag,
    Selector, SitedRef, ValuePayload, apply,
};
use fixture::len;
use geom_core::Tol;

/// The air between the two plates: 10 mm, the amendment's own example.
const SEPARATION: f64 = 10.0e-3;
/// Each plate's own thickness.
const THICKNESS: f64 = 1.0e-3;

/// **How far this fixture's upper face runs along its tilt**: a square
/// turned about a line through its middle along one side, so the other
/// side's length. A lean of `theta` spreads its heights by `theta` times it.
fn arm_of(half: f64) -> f64 {
    2.0 * half
}

fn mint(doc: &editor_core::ProfileDoc, node: AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the insert applies");
    let id = applied.record.minted.expect("an insert mints an id");
    (applied.doc, id)
}

/// A named cap of the prism `body`, read at `site`: the prism itself,
/// or a placement of it, whose copy carries the prism's name as it is.
fn cap(ev: &Evaluation<f64>, site: RecipeNodeId, body: RecipeNodeId, end: CapEnd) -> SitedRef {
    let sel =
        Selector::of(NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end)));
    let mut found = editor_core::test_support::selected(ev, body, &sel);
    assert_eq!(found.len(), 1, "one {end:?} cap on node {body:?}");
    SitedRef::new(site, found.remove(0))
}

/// **Two square plates of half-width `half`, the upper one TILTED by
/// `theta` about the x axis**, `SEPARATION` of air between their facing
/// caps, and a `Measure` reading the distance between the lower plate's
/// TOP cap and the upper plate's BOTTOM cap.
///
/// The tilt is authored as the upper plate's placement, the plane it
/// rests on spun about its x, so the DOCUMENT says "this plate is tilted" rather than the test saying
/// "these normals differ" — which is what makes each row a statement
/// about the measure and not about the predicate.
fn measures(half: f64, theta: f64) -> Result<f64, String> {
    let (ev, measure) = measured(half, theta);
    match ev.usable(measure) {
        Ok(v) => match &v.payload {
            ValuePayload::Measure { value, .. } => Ok(*value),
            other => Err(format!("not a measure: {}", other.kind_name())),
        },
        _ => Err(ev
            .node_error(measure)
            .map_or_else(|| "not evaluated".to_owned(), |e| format!("{:?}", e.kind))),
    }
}

/// [`measures`]' document, evaluated, and its measure node.
fn measured(half: f64, theta: f64) -> (Evaluation<f64>, RecipeNodeId) {
    let (ev, measure, _) = measured_between(half, theta);
    (ev, measure)
}

/// [`measured`], and the two faces its node reads.
fn measured_between(half: f64, theta: f64) -> (Evaluation<f64>, RecipeNodeId, [SitedRef; 2]) {
    let mut doc = ProfileDoc::empty(DocumentId::derive("m10-7-lever"), Tol::witness());
    let square = LoopProgram::polygon([(-half, -half), (half, -half), (half, half), (-half, half)])
        .expect("finite corners");
    let mut plates = Vec::new();
    for _ in 0..2 {
        let (next, profile) = mint(
            &doc,
            Node::Profile(ProfileProgram {
                loops: vec![square.clone().into()],
                ids: Vec::new(),
                on: None,
            }),
        );
        doc = next;
        let (next, prism) = mint(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(THICKNESS),
                slide: editor_core::straight(),
            },
        );
        doc = next;
        plates.push(prism);
    }
    // The upper plate's bottom cap rests on the lower one's frame
    // `THICKNESS + SEPARATION` up its z, that frame's xy spun by `theta`
    // about its x: the tilt is a number the pose reads, so nothing
    // decides it before the measure does.
    let up = editor_core::test_support::frame_on(
        &doc,
        &editor_core::Operand::from(plates[0]),
        &editor_core::test_support::shift([0.0, 0.0, THICKNESS + SEPARATION]),
        Tol::witness(),
    );
    let tilted = editor_core::Operand::Pose(Box::new(PoseDef::Spin {
        pose: RoleRead::through(up.clone(), PoseRole::Xy),
        about: RoleRead::through(up, PoseRole::X),
        by: fixture::ang(theta),
    }));
    let (doc, upper) = mint(
        &doc,
        crate::fixture::stood(editor_core::BodyRead::plain(editor_core::Operand::from(
            plates[1],
        ))),
    );
    let bottom = editor_core::Operand::select(
        plates[1],
        vec![fixture::fname(
            plates[1],
            editor_core::test_support::cap_role(
                &doc,
                plates[1],
                CapEnd::Start,
                geom_core::Tol::witness(),
            ),
        )],
    );
    let doc = fixture::with_values(
        doc,
        upper,
        editor_core::Mate {
            on: fixture::plane(bottom).into(),
            to: tilted.into(),
            // The bottom cap faces the frame's `xy` normal the same way:
            // the upper plate stands upended, its `z` along `−z`.
            sensed: Some(editor_core::Sensed {
                sense: editor_core::MateSense::Same,
                orient: editor_core::Orientation::new(
                    editor_core::SignedAxis::PlusX,
                    editor_core::SignedAxis::MinusZ,
                )
                .expect("x and z lie along two axes"),
            }),
        },
        vec![
            (
                editor_core::Coord::slide(editor_core::TargetAxis::X),
                editor_core::Formula::zero(editor_core::Dimension::Length),
            ),
            (
                editor_core::Coord::slide(editor_core::TargetAxis::Y),
                editor_core::Formula::zero(editor_core::Dimension::Length),
            ),
            (
                editor_core::Coord::SPIN,
                editor_core::Formula::zero(editor_core::Dimension::Angle),
            ),
        ],
    );

    let ev: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let faces = [
        cap(&ev, plates[0], plates[0], CapEnd::End),
        cap(&ev, upper, plates[1], CapEnd::Start),
    ];
    let refs = faces.to_vec();
    let expr = MeasurePrimitive::Distance { a: 0, b: 1 };
    let (doc, measure) = crate::fixture::measure_node(&doc, expr, refs);

    let ev: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    (ev, measure, faces)
}

/// **Two picked faces answer as a measure of them would**
/// ([`editor_core::entity_measure`]): the number, to its last bit, of
/// the pair at rest, and the refusal of the pair at 45°.
#[test]
fn two_faces_asked_alone_answer_as_their_measure_does() {
    for theta in [0.0, std::f64::consts::FRAC_PI_4] {
        let (ev, measure, faces) = measured_between(10.0e-3, theta);
        let [a, b] = faces.each_ref().map(|face| (face.at.into(), &face.name));
        let asked = editor_core::entity_measure(
            &ev,
            editor_core::PairMeasure::Distance,
            [a, b],
            Tol::witness(),
        )
        .expect("both faces are named");
        match (asked, ev.node_error(measure)) {
            (Ok(asked), None) => {
                assert_eq!(theta, 0.0, "45 degrees reads no distance: {asked}");
                let read = measures(10.0e-3, theta).expect("a number");
                assert_eq!(asked.to_bits(), read.to_bits(), "{asked} against {read}");
            }
            (Err(asked), Some(node)) => {
                assert_ne!(theta, 0.0, "the pair at rest is parallel: {asked:?}");
                assert_eq!(format!("{asked:?}"), format!("{:?}", node.kind));
            }
            (asked, node) => panic!("{theta}: {asked:?} against the node's {node:?}"),
        }
    }
}

/// **A small part's small tilt is a coincidence.**
///
/// Two 20 mm plates 10 mm apart, tilted so that the upper one's heights
/// spread by less than ε over it, where a metre of it would spread by more
/// than `K·ε`. Any `theta` in `(K·ε, ε / arm_of(10 mm))` does, and the row
/// takes the geometric middle.
#[test]
fn a_small_part_tilted_below_its_own_extent_reads_parallel() {
    let tol = Tol::witness();
    let arm = arm_of(10.0e-3);
    let (lo, hi) = (tol.k() * tol.eps(), tol.eps() / arm);
    assert!(
        lo < hi,
        "this run's band leaves no tilt the face reads parallel and a metre \
         would not: K = {} has to be under 1/arm = {}",
        tol.k(),
        1.0 / arm
    );
    let theta = (lo * hi).sqrt();
    let d = measures(10.0e-3, theta).unwrap_or_else(|e| {
        panic!(
            "a {theta} rad tilt across a 20 mm plate is a coincidence at this run's eps \
             ({}), since its heights spread by {} m over it: {e}",
            tol.eps(),
            theta * arm
        )
    });
    // The lower plate's TOP cap sits at `THICKNESS`, the upper plate's
    // BOTTOM cap at `THICKNESS + SEPARATION`: the air between them.
    assert!(
        (d - SEPARATION).abs() < 1.0e-6,
        "the distance is the authored air gap: {d}"
    );
}

/// **The other direction, which the lever must not lose.** The same pair
/// at 45° is not parallel by any lever, and the measure refuses typed
/// rather than reporting a number that is true of one point alone.
#[test]
fn a_large_tilt_still_refuses_typed() {
    let e = measures(10.0e-3, std::f64::consts::FRAC_PI_4)
        .expect_err("two planes at 45 degrees are not parallel");
    assert!(
        e.contains(geom_brep::PoseRead::PlanesParallel.key()),
        "the refusal names the predicate that decided it: {e}"
    );
}

/// **A tilt is priced over the face, not over the faces' separation.**
///
/// Two 200 mm plates 10 mm apart: the face runs twenty times the
/// separation, which is past the band's own width, so a tilt exists that
/// the EXTENT decides and the SEPARATION calls coincident. The two
/// conditions, again solved against this run's band rather than written
/// down:
///
/// * over the face: `theta * arm_of(200 mm) >= K*eps`, past the escalation
///   threshold, so the measure refuses;
/// * a separation-only lever: `theta * SEPARATION <= eps`, under the
///   coincidence threshold, so it would have reported a number.
///
/// Both hold for any `theta` in
/// `(K*eps / arm_of(200 mm), eps / SEPARATION)`, nonempty because the
/// arm is `arm_of(200 mm) / SEPARATION = 20` times the separation and
/// `K` is 10; the row takes the geometric middle, ~1.4 of headroom on
/// each side at every epsilon.
#[test]
fn a_tilt_only_the_extent_can_decide_is_decided() {
    let tol = Tol::witness();
    let arm = arm_of(100.0e-3);
    let (lo, hi) = (tol.k() * tol.eps() / arm, tol.eps() / SEPARATION);
    assert!(
        lo < hi,
        "this run's band leaves no tilt that tells the two levers apart: the arm is only \
         {} times the separation and K is {}",
        arm / SEPARATION,
        tol.k()
    );
    let theta = (lo * hi).sqrt();
    let e = match measures(100.0e-3, theta) {
        Err(e) => e,
        Ok(d) => panic!(
            "a {theta} rad tilt across 200 mm plates is a definite non-parallelism at this \
             run's eps ({}): the face's heights spread by {} m, past K*eps = {}, so the \
             measure has to refuse rather than report {d}",
            tol.eps(),
            theta * arm,
            tol.k() * tol.eps()
        ),
    };
    assert!(
        e.contains(geom_brep::PoseRead::PlanesParallel.key()),
        "the refusal names the predicate that decided it: {e}"
    );
}

/// **An undecided parallelism keeps the measure door's held sentence**
/// (D10's Measure ground is held). A tilt whose levered sine lands
/// inside the band, at the geometric middle of `(ε, K·ε)`, escalates;
/// the measure door raises it as `NodeErrorKind::MeasureEscalated`,
/// said "too close to call" with the bare escalation's tail.
#[test]
fn an_undecided_parallelism_keeps_the_measure_doors_sentence() {
    let tol = Tol::witness();
    let theta = tol.eps() * tol.k().sqrt() / arm_of(10.0e-3);
    let (ev, measure) = measured(10.0e-3, theta);
    let kind = &ev.node_error(measure).expect("the measure refused").kind;
    let editor_core::NodeErrorKind::MeasureEscalated { source, .. } = kind else {
        panic!("a tilt inside the band escalates at the measure door: {kind:?}");
    };
    assert_eq!(
        source.predicate,
        geom_brep::PoseRead::PlanesParallel.erased()
    );
    let shown = kind.to_string();
    assert_eq!(
        shown,
        format!("whether the two planes are parallel is too close to call: {source}"),
        "the measure door's held sentence"
    );
    assert!(
        shown.contains(" — a near-coincidence; Recourse: move the geometry"),
        "the bare escalation's tail: {shown}"
    );
}
