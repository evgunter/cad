//! **A pipe unions with what is built off its own end cap.** The pipe
//! is the ring `circle(1)`, `circle(0.6)` extruded 2; the same loops
//! drawn on one of its caps (`draw_on_face`, `OnFace::nearest`) are
//! revolved a quarter turn about a line in the cap's plane three units
//! off the pipe's axis, and the union of the pipe and that elbow is
//! measured against its closed form (Pappus: the section's area times
//! the path its centroid runs). The neighbours: the same with a solid
//! rod, and an extrude off the same cap.
//!
//! The pipe's walls and the elbow's both end on the cap's two rims: a
//! junction, which the glue door decides on each rim's identity and its
//! π wedge, so the straight wall and the bend, whose relative curvature
//! passes through zero at two points of each rim, are no second-order
//! question there. An edge of either body that ends on a rim, tangent to
//! the other's wall there, has that end's root factored by the crossing
//! layer (`geom_brep::curve_face::end_root`), and the seam the zip leaves
//! carries the rim edge's own description, its bend under-determined, so
//! the four poses that bend away from the pipe union at the closed form,
//! sound at tier 3 and 3′. The four that
//! bend back into the pipe are no junction (their walls leave the rim on
//! one side, a nested touch) and their bend changes sign round the rim,
//! so the walls cross beside it: the glue door refuses the overlap as an
//! arm not built
//! (`work/tang/a-nested-rim-whose-bend-changes-sign-has-no-overlap-arm.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{FRAC_PI_2, PI};

use editor_core::test_support::evaluate;
use editor_core::test_support::{ang, len};
use editor_core::{
    BodyRead, BooleanValue, CancelToken, CapEnd, DocEdit, EntityKind, EvalOptions, Evaluation,
    Formula, LoopProgram, Node, OnFace, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg,
    StableName, ValuePayload,
};
use geom_core::Tol;
use topo::ContactRecords;

const OUTER: f64 = 1.0;
const INNER: f64 = 0.6;
const LENGTH: f64 = 2.0;
/// The revolve axis's distance from the pipe's axis.
const BEND: f64 = 3.0;

/// What is built off the cap.
#[derive(Clone, Copy, Debug)]
enum OffCap {
    /// A quarter turn about the line through `(axis_x, axis_y)` heading
    /// `heading`, turned through `angle`.
    Elbow {
        axis_x: f64,
        axis_y: f64,
        heading: f64,
        angle: f64,
    },
    /// An extrude of the cap's loops, this far.
    Extrude(f64),
}

/// What the union of the pipe (or rod) and what is built off its cap
/// evaluated to.
struct Joined {
    ev: Evaluation<f64>,
    /// The pipe (or rod).
    base: RecipeNodeId,
    built: RecipeNodeId,
    union: RecipeNodeId,
}

fn insert(
    doc: ProfileDoc,
    node: Node<ProfileProgram<Formula>, Formula>,
) -> (ProfileDoc, RecipeNodeId) {
    let applied = doc
        .apply(
            &DocEdit::InsertNode {
                node: Box::new(node),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    (applied.doc, applied.record.minted.unwrap())
}

fn circle(r: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius: len(r),
    }
}

fn loops(hollow: bool) -> Vec<LoopProgram<Formula>> {
    if hollow {
        vec![circle(OUTER), circle(INNER)]
    } else {
        vec![circle(OUTER)]
    }
}

/// The section's area: the ring's, or the rod's disc.
fn section(hollow: bool) -> f64 {
    PI * (OUTER.powi(2) - if hollow { INNER.powi(2) } else { 0.0 })
}

/// The union's closed-form volume: the straight part plus what is
/// built off the cap, which meet only on the cap.
fn closed_form(hollow: bool, off: OffCap) -> f64 {
    let a = section(hollow);
    a * LENGTH
        + match off {
            OffCap::Elbow { angle, .. } => a * BEND * angle.abs(),
            OffCap::Extrude(d) => a * d,
        }
}

fn join(hollow: bool, end: CapEnd, off: OffCap) -> Joined {
    join_at(hollow, LENGTH, end, off)
}

/// [`join`], the pipe `length` long.
fn join_at(hollow: bool, length: f64, end: CapEnd, off: OffCap) -> Joined {
    join_drawn(hollow, length, end, off, loops(hollow))
}

/// [`join_at`], drawing `drawn` on the cap for the elbow's profile.
fn join_drawn(
    hollow: bool,
    length: f64,
    end: CapEnd,
    off: OffCap,
    drawn: Vec<LoopProgram<Formula>>,
) -> Joined {
    let doc = ProfileDoc::empty_derived("a_pipe_and_its_elbow", Tol::witness());
    let (doc, section) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: loops(hollow),
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, pipe) = insert(
        doc,
        Node::Extrude {
            profile: section.into(),
            distance: len(length),
        },
    );
    let cap = StableName {
        kind: EntityKind::Face,
        node: pipe,
        path: vec![RoleSeg::Cap(end)],
    };
    let drawn = editor_core::draw_on_face(
        &doc,
        BodyRead::plain(Operand::output(pipe, 0)),
        cap,
        drawn,
        OnFace::nearest(),
        &EvalOptions::default(),
        &CancelToken::new(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the loops draw on the {end:?} cap: {e}"));
    let built = match off {
        OffCap::Elbow {
            axis_x,
            axis_y,
            heading,
            angle,
        } => Node::Revolve {
            profile: drawn.profile.into(),
            axis: editor_core::Pose2Def::moved(
                editor_core::SketchAxis::X,
                [len(axis_x), len(axis_y)],
                ang(heading),
            )
            .into(),
            angle: ang(angle),
        },
        OffCap::Extrude(d) => Node::Extrude {
            profile: drawn.profile.into(),
            distance: len(d),
        },
    };
    let (doc, built) = insert(drawn.doc, built);
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![
                pipe.into(),
                BodyRead::plain(Operand::output(built, 0)),
            ]),
        },
    );
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    assert!(
        ev.node_error(built).is_none(),
        "what is built off the {end:?} cap builds ({off:?}): {:?}",
        ev.node_error(built).map(|e| e.kind.to_string())
    );
    Joined {
        ev,
        base: pipe,
        built,
        union,
    }
}

/// The eight elbows that build: either cap, the axis on either side,
/// either sign of the turn. (The other eight spellings put the profile
/// across the axis, which the revolve refuses on its own.) A turn of
/// +π/2 bends back into the pipe and −π/2 away from it, off either cap:
/// the Start cap's frame faces the other way, so off the End cap (z = 2)
/// the inward elbow spans z ∈ [−2, 2] and off the Start cap (z = 0)
/// z ∈ [0, 4].
fn the_eight_poses() -> [(CapEnd, OffCap); 8] {
    let q = FRAC_PI_2;
    let elbow = |axis_x, heading, angle| OffCap::Elbow {
        axis_x,
        axis_y: 0.0,
        heading,
        angle,
    };
    [
        (CapEnd::End, elbow(BEND, -q, q)),
        (CapEnd::End, elbow(BEND, -q, -q)),
        (CapEnd::End, elbow(-BEND, q, q)),
        (CapEnd::End, elbow(-BEND, q, -q)),
        (CapEnd::Start, elbow(BEND, -q, q)),
        (CapEnd::Start, elbow(BEND, -q, -q)),
        (CapEnd::Start, elbow(-BEND, q, q)),
        (CapEnd::Start, elbow(-BEND, q, -q)),
    ]
}

/// Whether a pose bends away from the pipe: a turn of −π/2.
fn bends_away(off: OffCap) -> bool {
    matches!(off, OffCap::Elbow { angle, .. } if angle < 0.0)
}

/// The union's refusal.
#[track_caller]
fn refusal<'j>(j: &'j Joined, what: &str) -> &'j topo::BooleanError {
    let refusal =
        j.ev.node_error(j.union)
            .unwrap_or_else(|| panic!("{what}: the union refuses"));
    match &refusal.kind {
        editor_core::NodeErrorKind::Boolean { error: e, .. } => e,
        other => panic!("{what}: a Boolean refusal: {other:?}"),
    }
}

/// A pose bent away builds one solid at `want`, sound at tier 3 and 3′.
#[track_caller]
fn builds_at(j: &Joined, want: f64, what: &str) {
    let built = built(j);
    assert_eq!(built.solids, 1, "{what}: one solid");
    assert!(built.tier3.is_ok(), "{what}: tier 3: {:?}", built.tier3);
    assert!(
        built.tier3_prime.is_ok(),
        "{what}: tier 3′: {:?}",
        built.tier3_prime
    );
    assert!(
        (built.volume - want).abs() <= 1e-12 * want,
        "{what}: volume {} against the closed form {want}",
        built.volume
    );
}

/// An elbow bent away about the line through `(BEND, 0)` turned `δ` about
/// the cap's normal: its bend's radius is `BEND·cos δ`, and the union's
/// closed form for the pipe (`hollow`) or the rod.
fn turned(hollow: bool, delta: f64) -> (OffCap, f64) {
    let off = OffCap::Elbow {
        axis_x: BEND,
        axis_y: 0.0,
        heading: -FRAC_PI_2 + delta,
        angle: -FRAC_PI_2,
    };
    let a = section(hollow);
    (off, a * LENGTH + a * BEND * delta.cos() * FRAC_PI_2)
}

/// **The four elbows bent away from the pipe glue a junction on both
/// rims**: every pair of walls ending on a rim, the pipe's cylinder and
/// the elbow's torus, is the routing's π seam with the faces leaving on
/// opposite sides and each body's own rim edge convex, and no other pair
/// glues. The union then passes the crossing layer, where an edge of one
/// body ending on the rim tangent to the other's wall has that end's root
/// factored, and builds at the closed form.
#[test]
fn an_elbow_bent_away_from_its_pipe_glues_a_junction_on_both_rims() {
    for (end, off) in the_eight_poses()
        .into_iter()
        .filter(|&(_, off)| bends_away(off))
    {
        let what = format!("pipe, {end:?} cap, {off:?}");
        let j = join(true, end, off);
        glues_its_walls_a_junction(&j, 8, &what);
        builds_at(&j, closed_form(true, off), &what);
    }
}

/// **The four elbows bent back into the pipe refuse their rims as an
/// overlap the Boolean does not build**, the pipe's and the rod's: each
/// wall pair leaves its rim on one side, and the bend's relative
/// curvature reads both signs round the rim, so the walls cross beside
/// it. That is a decided pose, not an in-band one, and the refusal names
/// the arm and its recourse, which the poses bent away follow
/// ([`an_elbow_bent_away_from_its_pipe_glues_a_junction_on_both_rims`]).
#[test]
fn an_elbow_bent_back_into_its_pipe_refuses_its_rims_as_an_unbuilt_overlap() {
    use topo::boolean::RimDoor;
    for hollow in [true, false] {
        for (end, off) in the_eight_poses()
            .into_iter()
            .filter(|&(_, off)| !bends_away(off))
        {
            let what = format!("hollow {hollow}, {end:?} cap, {off:?}");
            let j = join(hollow, end, off);
            let (walls, rest) = door(&j);
            assert!(
                !walls.is_empty()
                    && walls.iter().all(|d| matches!(
                        d,
                        RimDoor::Refused(topo::BooleanErrorKind::RimOverlapArmUnbuilt)
                    )),
                "{what}: each wall pair refuses as the overlap arm: {walls:?}"
            );
            assert!(
                rest.iter().all(|d| *d == RimDoor::NotTangent),
                "{what}: every other pair meets at a corner: {rest:?}"
            );
            assert!(
                matches!(
                    refusal(&j, &what),
                    topo::BooleanError::RimOverlapArmUnbuilt {
                        faces: [
                            (_, geom::SurfaceKind::Cylinder),
                            (_, geom::SurfaceKind::Torus)
                        ]
                    }
                ),
                "{what}: the union refuses as the overlap arm, the pipe's wall first: {:?}",
                refusal(&j, &what)
            );
            let text = j.ev.node_error(j.union).unwrap().kind.to_string();
            assert!(
                text.contains("Recourse: bend one part the other way"),
                "{what}: the refusal ends on its recourse: {text}"
            );
        }
    }
}

#[test]
fn a_rod_and_its_elbow_glue_one_junction() {
    let (end, off) = the_eight_poses()[1];
    assert!(bends_away(off));
    let j = join(false, end, off);
    glues_its_walls_a_junction(&j, 4, "rod");
    builds_at(&j, closed_form(false, off), "rod");
}

/// The neutral points moved off the routing's stations: the axis turned
/// two ε and a thousand ε about the cap's normal, an outward pose:
/// the seam is no jet-determinate one, described where it rests.
#[test]
fn an_elbow_whose_neutral_points_sit_between_the_stations_glues_a_junction() {
    for k in [2.0, 1e3] {
        let (off, want) = turned(true, k * Tol::witness().eps());
        let what = format!("turned {k}ε");
        let j = join(true, CapEnd::End, off);
        glues_its_walls_a_junction(&j, 8, &what);
        builds_at(&j, want, &what);
    }
}

/// **The neutral points in the end gaps of the rims' halves**: the axis
/// turned far enough that each half of each rim, split at the elbow's
/// ends, holds a neutral point between its end and its first or last
/// station, where every station reads one sign of `κ_rel`. Not certified
/// along the half, the seam is described where it rests, and the pipe
/// and the rod each union at the closed form.
#[test]
fn an_elbow_whose_neutral_points_sit_in_the_end_gaps_unions() {
    for delta in [1.15, 1.18, 1.21, -1.21] {
        for hollow in [true, false] {
            let (off, want) = turned(hollow, delta);
            builds_at(
                &join(hollow, CapEnd::End, off),
                want,
                &format!("turned {delta}, hollow {hollow}"),
            );
        }
    }
}

/// **A hooked elbow that comes back into its pipe is never a wrong body**
/// (R1's guard on PR 7432's second review): the axis 1.5 off the pipe's,
/// turned −3π/2 and −5π/4 off the End cap, the rod and the pipe. The
/// torus wall leaves the rim G1, so every wall pair on the rim glues a
/// junction, then comes back round into the pipe's wall away from the
/// rim. The arcs ending on the rim turn past a quarter turn, so their
/// windows are not the whole span and the crossing is the root doors'.
/// The union builds the hand-checked body: in the bend's plane a point of
/// the swept tube below the cap (`z < 2`) has its bend angle in
/// `(π, 3π/2]`, so it lies at `x > 1.5`, outside the pipe; the angle is
/// read off `(x, z)` alone, so the same holds off that plane. The two meet
/// only on the
/// cap, so the union is the section times `LENGTH + 1.5·|angle|`.
#[test]
fn a_hooked_elbow_that_comes_back_into_its_pipe_is_never_a_wrong_body() {
    use topo::boolean::RimDoor;
    for hollow in [false, true] {
        for angle in [-1.5 * PI, -1.25 * PI] {
            let what = format!("hollow {hollow}, turned {angle}");
            let off = OffCap::Elbow {
                axis_x: 1.5,
                axis_y: 0.0,
                heading: -FRAC_PI_2,
                angle,
            };
            let j = join(hollow, CapEnd::End, off);
            let (walls, rest) = door(&j);
            assert!(
                !walls.is_empty() && walls.iter().all(|d| *d == RimDoor::Junction),
                "{what}: every wall pair on the rim a junction: {walls:?}"
            );
            assert!(
                rest.iter().all(|d| *d == RimDoor::NotTangent),
                "{what}: every other pair meets at a corner: {rest:?}"
            );
            let want = section(hollow) * (LENGTH + 1.5 * angle.abs());
            builds_at(&j, want, &what);
        }
    }
}

/// The door's row for a pose bent away: `walls` pairs of a cylinder and a
/// torus sharing a rim, each glued a junction, and no other pair glued.
#[track_caller]
fn glues_its_walls_a_junction(j: &Joined, walls: usize, what: &str) {
    use topo::boolean::RimDoor;
    let (w, rest) = door(j);
    assert_eq!(w.len(), walls, "{what}: the wall pairs on the rims");
    assert!(
        w.iter().all(|d| *d == RimDoor::Junction),
        "{what}: every wall pair a junction: {w:?}"
    );
    assert!(
        rest.iter().all(|d| *d == RimDoor::NotTangent),
        "{what}: every other pair meets at a corner: {rest:?}"
    );
}

/// The extrude's walls continue the pipe's on one carrier, and each wall
/// meets the other body's coplanar cap at a corner all round its rim:
/// no junction is glued there, and the union is the one straight pipe.
#[test]
fn a_pipe_unions_with_an_extrude_off_its_own_cap() {
    let off = OffCap::Extrude(1.0);
    let j = join(true, CapEnd::End, off);
    let built = built(&j);
    assert_eq!(built.solids, 1, "one solid");
    assert_eq!(built.records, 0, "the continuation records no contact");
    assert!(built.tier3.is_ok(), "tier 3: {:?}", built.tier3);
    assert!(
        built.tier3_prime.is_ok(),
        "tier 3′: {:?}",
        built.tier3_prime
    );
    let want = closed_form(true, off);
    assert!(
        (built.volume - want).abs() <= 1e-12 * want,
        "volume {} against the closed form {want}",
        built.volume
    );
}

/// **What the glue door returns for each pair of the two bodies' faces
/// that share a rim** (`topo::boolean::rim_door`), the walls' pairs
/// apart from the rest: the pairs whose kinds are a cylinder and a
/// torus, and every other.
fn door(j: &Joined) -> (Vec<topo::boolean::RimDoor>, Vec<topo::boolean::RimDoor>) {
    let at_rest = |node| {
        topo::test_support::finished(
            "an operand",
            crate::corpus::body_of(&j.ev, node).clone(),
            Tol::witness(),
        )
    };
    let walls = |(ka, kb): (geom::SurfaceKind, geom::SurfaceKind)| {
        matches!(
            (ka, kb),
            (geom::SurfaceKind::Cylinder, geom::SurfaceKind::Torus)
        )
    };
    let rows = topo::boolean::rim_door(&at_rest(j.base), &at_rest(j.built), Tol::witness());
    let (w, rest): (Vec<_>, Vec<_>) = rows.into_iter().partition(|(kinds, _)| walls(*kinds));
    (
        w.into_iter().map(|(_, d)| d).collect(),
        rest.into_iter().map(|(_, d)| d).collect(),
    )
}

/// What a union that builds came to.
struct Built {
    solids: usize,
    records: usize,
    tier3: Result<(), Vec<topo::ValidationError>>,
    tier3_prime: Result<(), Vec<topo::ValidationError>>,
    volume: f64,
}

#[track_caller]
fn built(j: &Joined) -> Built {
    if let Some(e) = j.ev.node_error(j.union) {
        panic!("the union builds: {}", e.kind);
    }
    let body = crate::corpus::body_of(&j.ev, j.union);
    let none = ContactRecords::default();
    let value = j.ev.value(j.union).expect("a value");
    let held = value.contacts();
    let contacts = match &value.payload {
        ValuePayload::Boolean(BooleanValue::Body { .. }) => &held,
        _ => &none,
    };
    let finished = topo::test_support::finished("the union", body.clone(), Tol::witness());
    Built {
        solids: body.solids().count(),
        records: contacts.len(),
        tier3: topo::validate_geometric(&body, Tol::witness()),
        tier3_prime: topo::validate_pseudomanifold(&body, contacts, Tol::witness()),
        volume: topo::test_support::pinned_volume("the union", &finished, Tol::witness()).volume,
    }
}

/// The elbow bent away about the line through `3·(−sin δ, cos δ)`
/// heading `δ`: the bend's neutral point on each rim (where its relative
/// curvature across the rim passes through zero) sits `δ` round the rim
/// from the pipe's seam ruling and the rim's vertex, where edges end.
fn neutral_off_the_seam(delta: f64) -> OffCap {
    OffCap::Elbow {
        axis_x: -BEND * delta.sin(),
        axis_y: BEND * delta.cos(),
        heading: delta,
        angle: -FRAC_PI_2,
    }
}

/// **An edge ending at or near a neutral point stops where its distance
/// from it says** (the end-root door, `geom_brep::curve_face::end_root`,
/// through the union):
///
/// - on it, the end's root is of order four, read past, and the union
///   builds at the closed form;
/// - `ε` off it, the quadratic term reads in band: the end's order
///   escalates (`JunctionEndOrder`);
/// - `30ε`, `√ε/3` (`1e-5` at `ε = 1e-9`) and `3√ε` off it, the quadratic
///   term decides, the ruling meets the bend's carrier again `√(12δ)`
///   below the rim and stands at most `δ²/2` off it before that, so no
///   window short of that root clears the band: the window pivots on the
///   quartic, its spread holds the near root, which lies on the pipe's
///   side of the rim, and the union builds at the closed form.
#[test]
fn an_edge_ending_near_a_neutral_point_stops_where_its_distance_says() {
    let on = join(true, CapEnd::End, neutral_off_the_seam(0.0));
    builds_at(
        &on,
        closed_form(true, neutral_off_the_seam(0.0)),
        "on the neutral point",
    );
    let eps = Tol::witness().eps();
    let near = join(true, CapEnd::End, neutral_off_the_seam(eps));
    let e = refusal(&near, "ε off it");
    assert!(
        matches!(
            e,
            topo::BooleanError::CurvedPierceEscalated {
                decision: topo::BooleanDecision::JunctionEndOrder,
                ..
            }
        ),
        "ε off it, the order in band: {e:?}"
    );
    for (delta, what) in [
        (30.0 * eps, "30ε off it"),
        (eps.sqrt() / 3.0, "√ε/3 off it"),
        (3.0 * eps.sqrt(), "3√ε off it"),
    ] {
        let belt = join(true, CapEnd::End, neutral_off_the_seam(delta));
        builds_at(&belt, closed_form(true, neutral_off_the_seam(delta)), what);
    }
}

/// [`neutral_off_the_seam`], swept through `angle` rather than a quarter
/// turn.
fn short_off_the_seam(delta: f64, angle: f64) -> OffCap {
    match neutral_off_the_seam(delta) {
        OffCap::Elbow {
            axis_x,
            axis_y,
            heading,
            ..
        } => OffCap::Elbow {
            axis_x,
            axis_y,
            heading,
            angle: -angle,
        },
        other => other,
    }
}

/// **A short elbow near a neutral point refuses near its far rim.** At
/// `3√ε` off the neutral point the window past the pipe's seam ruling's end
/// is read past the order's own term, its spread `σ ≈ 8.8·ε^¼` holding
/// roots on the bend's carrier, and those are read off the bend only where
/// nothing but the rim bounds the bend within `σ` of the end. An elbow
/// swept so short that its far cap's rim lies `0.4σ` or `0.8σ` along the
/// bend from the end refuses `NearBoundary` (so do 5° and 2° at
/// `ε = 1e-6`, measured); swept `3σ`, it builds at the closed form.
#[test]
fn a_short_elbow_near_a_neutral_point_refuses_near_its_far_rim() {
    let eps = Tol::witness().eps();
    let delta = 3.0 * eps.sqrt();
    let spread = 8.8 * eps.powf(0.25);
    for share in [0.4, 0.8] {
        let what = format!("swept {share}σ");
        let j = join(
            true,
            CapEnd::End,
            short_off_the_seam(delta, share * spread / BEND),
        );
        let e = refusal(&j, &what);
        assert!(
            matches!(
                e,
                topo::BooleanError::JunctionEndUnread {
                    gap: topo::JunctionEndGap::NearBoundary,
                    ..
                }
            ),
            "{what}: the far rim within the spread: {e:?}"
        );
    }
    let off = short_off_the_seam(delta, 3.0 * spread / BEND);
    builds_at(
        &join(true, CapEnd::End, off),
        closed_form(true, off),
        "swept 3σ",
    );
}

/// **A short elbow off its neutral point refuses near its far rim, at the
/// order's own term.** `0.2` round the rim from the neutral point the
/// window past the pipe's seam ruling's end is read at its order, two,
/// its spread measured `σ ≤ 3.6·√(ε/δ)`, and the side reading places the
/// roots in it off the bend only where nothing but the rim bounds the bend
/// within `σ` of the end. Swept so short that its far cap's rim lies
/// `0.4σ` or `0.8σ` along the bend from the end, the elbow refuses
/// `NearBoundary`; swept `3σ`, or the quarter turn, it builds at the
/// closed form.
#[test]
fn a_short_elbow_off_its_neutral_point_refuses_near_its_far_rim() {
    let eps = Tol::witness().eps();
    let delta = 0.2;
    let spread = 3.6 * (eps / delta).sqrt();
    for share in [0.4, 0.8] {
        let what = format!("swept {share}σ");
        let j = join(
            true,
            CapEnd::End,
            short_off_the_seam(delta, share * spread / BEND),
        );
        let e = refusal(&j, &what);
        assert!(
            matches!(
                e,
                topo::BooleanError::JunctionEndUnread {
                    gap: topo::JunctionEndGap::NearBoundary,
                    ..
                }
            ),
            "{what}: the far rim within the spread: {e:?}"
        );
    }
    for (angle, what) in [
        (3.0 * spread / BEND, "swept 3σ"),
        (FRAC_PI_2, "a quarter turn"),
    ] {
        let off = short_off_the_seam(delta, angle);
        builds_at(&join(true, CapEnd::End, off), closed_form(true, off), what);
    }
}

/// **A root of the rest of the span is found, not covered.** A pipe 4
/// long: its seam ruling `x = 1` meets the bend's carrier again at
/// `z = 4 − √12`, inside its span and off the bend's face. The window past
/// the rim end stops short of it, the root doors place it off the face,
/// and the union passes the crossing layer.
#[test]
fn a_long_pipe_whose_ruling_meets_the_bends_carrier_again_passes_the_crossing_layer() {
    let (end, off) = the_eight_poses()[1];
    assert!(bends_away(off));
    let a = section(true);
    builds_at(
        &join_at(true, 4.0, end, off),
        a * 4.0 + a * BEND * FRAC_PI_2,
        "a pipe 4 long",
    );
}

/// **A neutral point in band of a routing station is an undecided bend,
/// not an undecided seam**: the wedge is a decided π at every station,
/// and only the bend's sagitta lands in the band at one, so the rim
/// routes a seam, glues a junction, and the seam is described where it
/// rests. Off the seam ruling by `δ` = 10ε, 30ε and 100ε
/// (`neutral_off_the_seam`), the
/// neutral point sits at a rim vertex the routing reads: the junction
/// glues, and the union reaches the crossing layer, where the edge ending
/// there stops on its end's order in band at `10ε` and is read past at
/// `30ε` and `100ε`
/// (`an_edge_ending_near_a_neutral_point_stops_where_its_distance_says`).
/// The axis turned `20ε` puts the neutral point in band of a seam edge's
/// station: the junction glues, and the seam's description, which its
/// bend decides, refuses typed on the bend.
#[test]
fn an_elbow_whose_neutral_point_sits_in_band_of_a_station_glues_a_junction() {
    // 1e-8, 3e-8 and 1e-7 at ε = 1e-9, where the station's margin `≈ δ/6`
    // lands in band for the first two; the same multiples of ε at every ε.
    let eps = Tol::witness().eps();
    for delta in [10.0 * eps, 30.0 * eps, 100.0 * eps] {
        let off = neutral_off_the_seam(delta);
        let what = format!("δ {delta:e} off the seam");
        let j = join(true, CapEnd::End, off);
        glues_its_walls_a_junction(&j, 8, &what);
        if delta < 20.0 * eps {
            let e = refusal(&j, &what);
            assert!(
                matches!(
                    e,
                    topo::BooleanError::CurvedPierceEscalated {
                        decision: topo::BooleanDecision::JunctionEndOrder,
                        ..
                    }
                ),
                "{what}: past the glue door, the end's order in band: {e:?}"
            );
        } else {
            builds_at(&j, closed_form(true, off), &what);
        }
    }
    let (off, _) = turned(true, 20.0 * Tol::witness().eps());
    let j = join(true, CapEnd::End, off);
    glues_its_walls_a_junction(&j, 8, "turned 20ε");
    let e = refusal(&j, "turned 20ε");
    assert!(
        matches!(e.escalated(), Some((topo::BooleanDecision::SeamJet, _))),
        "turned 20ε: the seam's description, on its bend in band: {e:?}"
    );
}

/// The ring split in two with its first vertex `phase` round from `+x`.
fn split_loops(hollow: bool, phase: f64) -> Vec<LoopProgram<Formula>> {
    let split = |r: f64| LoopProgram::CircleSplit {
        centre: [len(0.0), len(0.0)],
        radius: len(r),
        n: 2,
        phase: ang(phase),
    };
    if hollow {
        vec![split(OUTER), split(INNER)]
    } else {
        vec![split(OUTER)]
    }
}

/// **An elbow whose rim vertices sit off the pipe's**: its profile is
/// the ring drawn as two half arcs whose first vertex is `phase` round
/// from the pipe's, so each of its rim vertices lies inside a rim edge of
/// the pipe. The pipe and the rod each union at the closed form.
#[test]
fn an_elbow_drawn_with_its_rim_vertices_off_the_pipes_unions() {
    let (end, off) = the_eight_poses()[1];
    for phase in [0.3, 1.0] {
        for hollow in [true, false] {
            let j = join_drawn(hollow, LENGTH, end, off, split_loops(hollow, phase));
            builds_at(
                &j,
                closed_form(hollow, off),
                &format!("phase {phase}, hollow {hollow}"),
            );
        }
    }
}

/// **Two elbows off one section, their bends turned a little apart, union
/// into one pipe** at the closed form. They part by no more than the turn of
/// their bends, so each seam of the one keeps within the band's zero of the
/// other's wall for some `∛ε` metres. They are revolved off the section
/// itself, and not off a cap, and joined as bodies.
#[test]
fn an_elbow_unions_with_an_elbow_turned_a_little_off_its_bend() {
    let tol = Tol::witness();
    for turn in [0.3, 1.0].map(|share: f64| share * tol.eps().sqrt()) {
        let doc = ProfileDoc::empty_derived("two_elbows_off_one_section", tol);
        let profile = ProfileProgram {
            loops: loops(true),
            ids: Vec::new(),
            on: None,
        };
        let (doc, drawn) = insert(doc, Node::Profile(profile));
        let revolve = |(x, y): (f64, f64), heading, angle| Node::Revolve {
            profile: drawn.into(),
            axis: editor_core::Pose2Def::moved(
                editor_core::SketchAxis::X,
                [len(x), len(y)],
                ang(heading),
            )
            .into(),
            angle: ang(angle),
        };
        let (doc, ahead) = insert(doc, revolve((0.0, BEND), 0.0, 1.0));
        let about = (-BEND * turn.sin(), BEND * turn.cos());
        let (doc, behind) = insert(doc, revolve(about, turn, -1.0));
        let (options, token) = (EvalOptions::default(), CancelToken::new());
        let ev = evaluate::<f64>(&doc, None, &token, &options, tol);
        let [ahead, behind] = [ahead, behind].map(|id| {
            let ValuePayload::Body(held) = &ev.value(id).unwrap().payload else {
                panic!("turned {turn:e}: an elbow is no body");
            };
            let body = match editor_core::in_space(held) {
                None => topo::Body::clone(held.body()),
                Some(moved) => topo::transform_rigid(held.body(), &moved).unwrap(),
            };
            topo::test_support::finished("an elbow", body, tol)
        });
        let union = topo::union(&ahead, &behind, tol)
            .unwrap_or_else(|e| panic!("turned {turn:e}: refused {e:?}"));
        let union = union.body().unwrap();
        let volume = topo::test_support::pinned_volume("the union", &union.body, tol).volume;
        let want = section(true) * 2.0 * BEND;
        assert!(
            (volume / want - 1.0).abs() < 1e-9,
            "turned {turn:e}: {volume} for {want}"
        );
    }
}
