//! **INTENT stage 5 C — a finding refuses only where an assertion could
//! have quieted it** (spec §4 "Severity and the refusing path"; CHECKS
//! DS6; D10 `[assertions.quiet]`).
//!
//! `InterferenceFinding::quieting` asks the quieting rule itself: a
//! finding carries a pair exactly when some holding `Gap ≤ −δ` over a
//! pair of its bounding faces (one of each copy, either role order)
//! would quiet it, the pair it carries is one that does, and
//! `enforce_checks` at `Error` refuses exactly the loud findings that
//! carry one. Each row authors every such candidate in turn and holds
//! the finding to all three.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;
use crate::fixture::{ang, in_world, insert, len, len2, place, scl, slid, square};
use editor_core::{
    AssertionRelation, Bodies, ChecksConfig, FaceSite, Formula, InterferenceFinding, LoopEntry,
    LoopProgram, MeasurePrimitive, Node, Overlap, ProfileDoc, ProfileProgram, ProgramArcData,
    ProgramStep, ProgramTarget, RecipeNodeId, Severity, enforce_checks,
};
use geom_core::Tol;

fn report(doc: &ProfileDoc) -> editor_core::ChecksReport {
    let run = corpus::eval::<f64>(doc);
    editor_core::run_checks(
        doc,
        &run,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the checks run: {e}"))
}

fn findings(doc: &ProfileDoc) -> Vec<InterferenceFinding> {
    crate::fixture::interference(&report(doc).findings)
}

fn refused_at_error(doc: &ProfileDoc) -> bool {
    let error = ChecksConfig {
        at_rest: Severity::Error,
        ..ChecksConfig::default()
    };
    enforce_checks(&report(doc), &error).is_err()
}

fn prism(doc: ProfileDoc, loops: Vec<LoopEntry<Formula>>, h: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(h),
            slide: editor_core::straight(),
        },
    )
}

fn circle(cx: f64, cy: f64, r: f64) -> LoopProgram<Formula> {
    LoopProgram::<Formula>::circle(cx, cy, r).expect("a literal circle")
}

fn outline(h: f64) -> LoopEntry<Formula> {
    crate::fixture::desc(vec![square(0.0, 0.0, h)])
        .loops
        .remove(0)
}

/// `doc` with a holding-or-not `Gap(outer, inner) ≤ −1e-5`, and the
/// assertion.
fn with_gap(doc: &ProfileDoc, outer: &FaceSite, inner: &FaceSite) -> (ProfileDoc, RecipeNodeId) {
    gap_over(
        doc,
        [
            face_of(doc, outer.copy.var, outer.face.clone()),
            face_of(doc, inner.copy.var, inner.face.clone()),
        ],
    )
}

/// **The face `name` of the copy `copy`, as a measure reads it**: off the
/// copy read plainly, or, where a binder yields the copy, off its member
/// at the binder's own key, `xs[k]` (D10 `[repetition]`).
fn face_of(
    doc: &ProfileDoc,
    copy: editor_core::VarId,
    name: editor_core::StableName,
) -> editor_core::Operand {
    let read = editor_core::Operand::Var(copy);
    let body = if doc.yielding(copy).is_some() {
        crate::fixture::member_here(doc, read)
    } else {
        editor_core::BodyRead::plain(read)
    };
    editor_core::Operand::Select {
        body: Box::new(body),
        names: vec![name],
    }
}

/// `Gap(outer, inner) ≤ −1e-5` over two operands: the document after
/// it, and the assertion.
fn gap_over(doc: &ProfileDoc, refs: [editor_core::Operand; 2]) -> (ProfileDoc, RecipeNodeId) {
    let (d, measure) = crate::fixture::measure_node(
        doc,
        MeasurePrimitive::Gap { outer: 0, inner: 1 },
        refs.to_vec(),
    );
    let value = crate::fixture::value_of(&d, measure);
    insert(
        d,
        Node::Assertion(editor_core::Claim::Value {
            value,
            bound: len(-1e-5),
            relation: AssertionRelation::AtMost,
        }),
    )
}

/// **The rule `quieting` states, held on `doc`**: for each of its
/// interference findings, whether some `Gap ≤ −1e-5` over a pair of its
/// bounding faces (one of each copy, both role orders), written in the
/// rule's language (each face by the name its copy holds it by, and a
/// family member's also by the name its member wraps, so the assertion
/// reaches the index) and holding at every member, quiets it is exactly
/// whether it carries a pair (completeness, and soundness); a
/// `Gap ≤ −1e-5` over the references it carries holds at every member
/// and quiets it; and `Error` refuses exactly when a loud finding
/// carrying a pair is present. Answers whether each finding carries one.
fn holds_the_rule(label: &str, doc: &ProfileDoc) -> Vec<bool> {
    quieting_orders(label, doc)
        .iter()
        .map(|orders| !orders.is_empty())
        .collect()
}

/// [`holds_the_rule`], answering for each finding the role orders
/// `(outer, inner)` of its bounding faces a holding `Gap` over quiets it.
fn quieting_orders(label: &str, doc: &ProfileDoc) -> Vec<Vec<(FaceSite, FaceSite)>> {
    let found = findings(doc);
    assert!(!found.is_empty(), "{label}: the premise, an overlap");
    let mut quietable = Vec::new();
    for finding in &found {
        let Overlap::Bounded { faces } = &finding.overlap else {
            assert!(
                finding.quieting.is_none(),
                "{label}: an unlocalized overlap: {finding:?}"
            );
            quietable.push(Vec::new());
            continue;
        };
        let quiets_by = |(d, assertion): (ProfileDoc, RecipeNodeId)| {
            let run = corpus::eval::<f64>(&d);
            crate::a_check_carries_the_assertion_that_quiets_it::verdicts(&run, assertion)
                .iter()
                .all(|&holds| holds)
                && findings(&d).iter().any(|f| {
                    f.a == finding.a
                        && f.b == finding.b
                        && matches!(&f.overlap, Overlap::Bounded { faces: held } if held == faces)
                        && f.quiet == Some(assertion)
                })
        };
        // A face as its copy's read is written: by the name the copy
        // holds it by, and, for a family's member, by the name the
        // member wraps too.
        let written = |site: &FaceSite| {
            let mut names = vec![site.face.clone()];
            if let [editor_core::RoleSeg::Member { of, .. }] = site.face.path.as_slice() {
                names.push((**of).clone());
            }
            names
                .into_iter()
                .map(|name| face_of(doc, site.copy.var, name))
                .collect::<Vec<_>>()
        };
        let mut orders = Vec::new();
        for x in faces.iter().filter(|s| s.copy == finding.a) {
            for y in faces.iter().filter(|s| s.copy == finding.b) {
                for (outer, inner) in [(x, y), (y, x)] {
                    let mut quieted = quiets_by(with_gap(doc, outer, inner));
                    for o in written(outer) {
                        for i in written(inner) {
                            quieted |= quiets_by(gap_over(doc, [o.clone(), i]));
                        }
                    }
                    if quieted {
                        orders.push((outer.clone(), inner.clone()));
                    }
                }
            }
        }
        let quieted = !orders.is_empty();
        if let Some(pair) = &finding.quieting {
            assert!(
                faces.contains(&pair.outer) && faces.contains(&pair.inner),
                "{label}: the pair is two of the bounding faces: {finding:?}"
            );
            let [outer, inner] = &pair.references;
            assert!(
                quiets_by(gap_over(doc, [outer.operand(doc), inner.operand(doc)])),
                "{label}: a Gap over the carried references quiets it: {finding:?}"
            );
        }
        assert_eq!(
            finding.quieting.is_some(),
            quieted,
            "{label}: a pair is carried exactly where an assertion quiets it: {finding:?}"
        );
        quietable.push(orders);
    }
    assert_eq!(
        refused_at_error(doc),
        found.iter().any(|f| f.quieting.is_some() && f.is_loud()),
        "{label}: Error refuses exactly a loud finding that carries a pair"
    );
    recourse_is_rendered_from_the_pair(label, doc);
    quietable
}

/// **An interference finding's recourse is rendered from the pair it
/// carries**: a loud finding carrying a pair offers the negative `Gap`
/// over it, by its two faces' names; one carrying none names moving and
/// combining alone; a quiet one offers nothing.
fn recourse_is_rendered_from_the_pair(label: &str, doc: &ProfileDoc) {
    let by = editor_core::Speaker::of(doc);
    for found in &report(doc).findings {
        let editor_core::CheckEvidence::Interference { finding } = &found.evidence else {
            continue;
        };
        let said = editor_core::Said(found, by).sentence().to_string();
        let ending = match (&finding.quieting, found.quiet) {
            (_, Some(_)) => {
                assert!(
                    !said.contains("Recourse"),
                    "{label}: a quiet finding offers nothing: {said}"
                );
                continue;
            }
            (Some(pair), None) => format!(
                " — Recourse: move the two apart, combine them with a boolean if they are one \
                 body, or, for a fit meant to interfere, assert a negative Gap between {}",
                pair.said(by)
            ),
            (None, None) => {
                " — Recourse: move the two apart, or combine them with a boolean if they are one \
                 body"
                    .to_owned()
            }
        };
        assert!(
            said.ends_with(&ending),
            "{label}: the recourse is {ending:?}: {said}"
        );
    }
}

/// **An overlap a family's copy bounds carries the family's `Gap`, and
/// one between two members of a family carries none.** Fins sunk into
/// their base overlap it, each member against the one base, and caps
/// sunk into their fins overlap them, the member at `k` of each family:
/// a `Gap` over the face each member names (the fins' foot and the
/// base's top; the caps' foot and the fins' top), each written off its
/// family read plainly, reaches the index, holds at every member, and
/// quiets each member's overlap, so each finding carries it and refuses
/// at `Error` while loud. Fins closer than their width overlap each
/// other, two members of one family, which no assertion the rule reads
/// separates: no pair, no refusal.
///
/// *Breaks if* a finding carries a pair the rule does not take as
/// written, or carries none where a family `Gap` would quiet it, so
/// that `Error` passes an overlap the document could say.
#[test]
fn an_overlap_a_familys_copy_bounds_carries_the_familys_gap() {
    use crate::a_check_carries_the_assertion_that_quiets_it::{family, fins_at};
    let sunk = fins_at(3, 0.75, (0.9, 0.0)).0;
    let capped = {
        let (doc, k, _) = fins_at(3, 0.75, (1.0, 0.0));
        let (doc, cap) = crate::blocks::block(doc, (0.25, 0.5), (0.5, 1.5), 0.5);
        family(doc, cap, k, 0.75, (2.15, 0.0)).0
    };
    let touching = fins_at(3, 0.2, (1.0, 0.0)).0;
    for (label, doc, carries) in [
        ("fins sunk into their base", sunk, true),
        ("caps sunk into their fins", capped, true),
        ("fins overlapping each other", touching, false),
    ] {
        let doc = editor_core::test_support::assemble_world_copies(doc, Tol::witness());
        let quietable = holds_the_rule(label, &doc);
        assert!(
            quietable.iter().all(|&q| q == carries),
            "{label}: every finding carries a pair: {carries}: {quietable:?}"
        );
        assert_eq!(refused_at_error(&doc), carries, "{label}: Error refuses");
    }
}

/// **A pin bottoming through a blind bore is quietable, and refuses at
/// `Error` until quieted.** Its overlap lies between the plate's top and
/// the pin's bottom, so a `Gap` over those quiets it, though one over the
/// bore and the pin's wall does not (the slug past the floor crosses the
/// bore's carrier).
#[test]
fn a_blind_bore_pin_is_quietable_and_refuses_until_quieted() {
    let doc = ProfileDoc::empty_derived("s5c-q-blind", Tol::witness());
    let (doc, holed) = prism(doc, vec![outline(1.0), circle(0.0, 0.0, 0.5).into()], 1.0);
    let (doc, floor) = prism(doc, vec![outline(1.0)], 0.5);
    let (doc, floor) = slid(doc, holed, floor, [0.0, 0.0, -0.5]);
    let (doc, plate) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![holed.into(), floor.into()]),
        },
    );
    let (doc, pin) = prism(doc, vec![circle(0.0, 0.0, 0.505).into()], 1.7);
    let (doc, _) = place(doc, plate);
    let (doc, _) = in_world(
        doc,
        pin,
        &editor_core::test_support::shift([0.0, 0.0, -0.2]),
    );
    assert_eq!(holds_the_rule("blind bore", &doc), vec![true]);
}

/// **The blind-bore pin quiets alike when both copies stand turned and
/// off the origin**: the same plate and pin, each turned a quarter turn
/// about `z` and moved off the origin. They stand under two maps, and
/// the gather computes in the plate's frame (`Framed::computing_among`),
/// so the overlap is localized there, where the product's faces and
/// carriers stand, the pin moved into it once; the rule holds as it does
/// at rest. That a product in a shared frame localizes in it, moving no
/// copy, is `product_finishes_once`'s
/// `a_product_in_one_shared_frame_localizes_in_it_moving_no_copy`.
#[test]
fn a_blind_bore_pin_in_a_turned_frame_is_quietable() {
    let doc = ProfileDoc::empty_derived("s5c-q-blind-turned", Tol::witness());
    let (doc, holed) = prism(doc, vec![outline(1.0), circle(0.0, 0.0, 0.5).into()], 1.0);
    let (doc, floor) = prism(doc, vec![outline(1.0)], 0.5);
    let (doc, floor) = slid(doc, holed, floor, [0.0, 0.0, -0.5]);
    let (doc, plate) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![holed.into(), floor.into()]),
        },
    );
    let (doc, pin) = prism(doc, vec![circle(0.0, 0.0, 0.505).into()], 1.7);
    let turned = |z: f64| {
        editor_core::test_support::pose(
            [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            [3.0, 1.0, 2.0 + z],
        )
    };
    let (doc, _) = in_world(doc, plate, &turned(0.0));
    let (doc, _) = in_world(doc, pin, &turned(-0.2));
    assert_eq!(holds_the_rule("blind bore, turned", &doc), vec![true]);
}

/// **A coaxial press fit is quietable** (a curved pair): a `Gap` between
/// the bore and the pin's wall quiets it, and unasserted it refuses at
/// `Error`.
#[test]
fn a_coaxial_press_fit_is_quietable() {
    let (doc, ..) = crate::intent_s5_b_interference::bore_and_pin(0.505);
    assert_eq!(holds_the_rule("press fit", &doc), vec![true]);
}

/// **A headed press fit is quietable** (a curved pair): the head's
/// underside rests on the plate's top, and the census records that round
/// seat by its pair of faces alone, its corners not asked for (SCALAR PR
/// 11219, "A corner on record clears its touch, and not the wall that leaves
/// it"). The rest is a contact of its own, so it no longer rides the
/// overlap's evidence, and a holding `Gap` between the bore and the shank
/// quiets the overlap as it does [`a_coaxial_press_fit_is_quietable`]'s.
/// Before that PR both faces' curved rims left the pair undecided, and no
/// assertion quieted it.
#[test]
fn a_headed_press_fit_is_quietable() {
    let doc = ProfileDoc::empty_derived("s5c-q-headed", Tol::witness());
    let (doc, plate) = prism(doc, vec![outline(1.0), circle(0.0, 0.0, 0.5).into()], 1.0);
    let (doc, shank) = prism(doc, vec![circle(0.0, 0.0, 0.505).into()], 1.5);
    let (doc, head) = prism(doc, vec![circle(0.0, 0.0, 0.8).into()], 0.2);
    let (doc, head) = slid(doc, shank, head, [0.0, 0.0, 1.5]);
    let (doc, pin) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![shank.into(), head.into()]),
        },
    );
    let (doc, _) = place(doc, plate);
    let (doc, _) = in_world(
        doc,
        pin,
        &editor_core::test_support::shift([0.0, 0.0, -0.5]),
    );
    assert_eq!(holds_the_rule("headed press", &doc), vec![true]);
}

/// A closed meridian through `points`, straight between them, revolved a
/// full turn about its profile's y axis.
fn spun(doc: ProfileDoc, points: &[(f64, f64)]) -> (ProfileDoc, RecipeNodeId) {
    let mut steps = vec![ProgramStep::Start(len2([points[0].0, points[0].1]).into())];
    steps.extend(
        points[1..]
            .iter()
            .map(|&(x, y)| ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]).into()))),
    );
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    revolved(doc, steps)
}

/// A ball of radius `r` about the origin, its poles on its profile's y
/// axis.
fn ball(doc: ProfileDoc, r: f64) -> (ProfileDoc, RecipeNodeId) {
    revolved(
        doc,
        vec![
            ProgramStep::Start(len2([0.0, -r]).into()),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([0.0, r]).into()),
                b: scl(1.0),
            }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    )
}

fn revolved(doc: ProfileDoc, chain: Vec<ProgramStep<Formula>>) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(chain).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        crate::fixture::revolve_about(
            p,
            (0.0, 0.0),
            crate::fixture::along_y(),
            ang(std::f64::consts::TAU),
        ),
    )
}

/// `node`'s output placed in the world `y` up.
fn up(doc: ProfileDoc, node: RecipeNodeId, y: f64) -> ProfileDoc {
    stood(doc, node, &editor_core::test_support::shift([0.0, y, 0.0]))
}

/// `node`'s output stood in the world at `frame`.
fn stood(doc: ProfileDoc, node: RecipeNodeId, frame: &geom_core::RigidMotion<f64>) -> ProfileDoc {
    let read = editor_core::Operand::Var(doc.output(node, 0).expect("a body"));
    in_world(doc, read, frame).0
}

/// A quarter turn about `y`, then a move by `by`.
fn quarter_about_y(by: [f64; 3]) -> geom_core::RigidMotion<f64> {
    editor_core::test_support::pose([[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]], by)
}

/// A ball of radius 1 with a concentric cavity of radius `cavity`, each
/// with its poles on its profile's y axis.
fn socket(doc: ProfileDoc, cavity: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, outer) = ball(doc, 1.0);
    let (doc, hollow) = ball(doc, cavity);
    let (doc, hollow) = slid(
        doc,
        editor_core::Operand::output(outer, 0),
        editor_core::Operand::output(hollow, 0),
        [0.0; 3],
    );
    insert(
        doc,
        Node::Subtract {
            from: editor_core::Operand::output(outer, 0).into(),
            tool: hollow.into(),
        },
    )
}

/// **A ball pressed into a socket is quietable in either role order**
/// (a sphere pair), wherever the two charts' poles and seams lie: a ball
/// of radius 0.52 in a socket of 0.5, concentric, off the socket's
/// centre by `[0.008, 0.012, 0.004]` (inside the interference, so the
/// ball's near side still reads −0.005 into the socket), and concentric
/// with its poles a quarter turn about `x` from the socket's. Each
/// overlap lies between the two carriers (outside the socket's, inside
/// the ball's), so a `Gap` between the socket and the ball quiets it,
/// the socket first or the ball, and unasserted it refuses at `Error`.
/// Turned, the regions past the two carriers are built on charts a
/// quarter turn apart: each follows its own carrier's chart.
#[test]
fn a_ball_in_a_socket_is_quietable() {
    let x_quarter = editor_core::test_support::pose(
        [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
        [0.0; 3],
    );
    for (label, at) in [
        ("concentric", editor_core::test_support::shift([0.0; 3])),
        (
            "off centre",
            editor_core::test_support::shift([0.008, 0.012, 0.004]),
        ),
        ("poles turned", x_quarter),
    ] {
        let doc = ProfileDoc::empty_derived("s5c-q-ball", Tol::witness());
        let (doc, socket) = socket(doc, 0.5);
        let (doc, b) = ball(doc, 0.52);
        let (doc, _) = place(doc, socket);
        let doc = stood(doc, b, &at);
        let [orders] = quieting_orders(label, &doc)
            .try_into()
            .unwrap_or_else(|o: Vec<_>| panic!("{label}: one finding: {o:?}"));
        assert_eq!(orders.len(), 2, "{label}: in both role orders: {orders:?}");
    }
}

/// **A ball in a dimple shallower than a hemisphere is quietable**: a
/// disc plate under `y = 0` cut by a sphere of radius 0.4 about
/// `y = 0.3`, and a ball of radius 0.42 about the same point. The ball
/// meets the plate in the dimple's cap alone, and the overlap lies
/// between the two spheres, so a `Gap` between the dimple and the ball
/// quiets it.
#[test]
fn a_ball_in_a_shallow_dimple_is_quietable() {
    let doc = ProfileDoc::empty_derived("s5c-q-dimple", Tol::witness());
    let (doc, disc) = spun(doc, &[(0.0, -1.0), (1.0, -1.0), (1.0, 0.0), (0.0, 0.0)]);
    let (doc, cut) = ball(doc, 0.4);
    let (doc, cut) = slid(
        doc,
        editor_core::Operand::output(disc, 0),
        editor_core::Operand::output(cut, 0),
        [0.0, 0.3, 0.0],
    );
    let (doc, plate) = insert(
        doc,
        Node::Subtract {
            from: editor_core::Operand::output(disc, 0).into(),
            tool: cut.into(),
        },
    );
    let (doc, b) = ball(doc, 0.42);
    let (doc, _) = place(doc, plate);
    let doc = up(doc, b, 0.3);
    assert_eq!(holds_the_rule("ball in dimple", &doc), vec![true]);
}

/// **A ball pressed into a plate's top is quietable** (a plane and a
/// sphere): a disc plate under `y = 0` and a ball of radius 0.5 about
/// `y = 0.45`, its poles on the plate's normal. The overlap is the cap
/// below the top, inside the ball, so a `Gap` between the top and the
/// ball quiets it.
#[test]
fn a_ball_pressed_into_a_plates_top_is_quietable() {
    let doc = ProfileDoc::empty_derived("s5c-q-ball-plate", Tol::witness());
    let (doc, plate) = spun(doc, &[(0.0, -1.0), (1.0, -1.0), (1.0, 0.0), (0.0, 0.0)]);
    let (doc, b) = ball(doc, 0.5);
    let (doc, _) = place(doc, plate);
    let doc = up(doc, b, 0.45);
    assert_eq!(holds_the_rule("ball on plate", &doc), vec![true]);
}

/// **An overlap reaching past a sphere's carrier stays loud under every
/// holding `Gap`**: the region past the carrier finds it, so the
/// finding carries no pair. A socket of 0.5 with a post of radius 0.1
/// standing in its cavity up to `y = −0.3`, and a ball of 0.52 about the
/// centre: the overlap holds the post's foot, inside the socket's
/// carrier, so `Gap(socket, ball)` holds in both role orders and quiets
/// neither. A plate with a dome of 0.52 about a point 0.1 under its top,
/// and a block sunk 0.1 into the plate, its socket of 0.5 opening at its
/// bottom about the same point: the overlap holds the slab the block is
/// sunk by, outside the dome's carrier, so `Gap(dome, socket)` holds and
/// stays loud. The ball and the block stand a quarter turn about `y`, so
/// no seams cross and it is the region that decides each.
///
/// *Breaks if* the region past a sphere's carrier is built too small or
/// away from the carrier, so that its intersection with the overlap is
/// empty and the finding carries a `Gap` that does not bound it.
#[test]
fn an_overlap_past_a_spheres_carrier_is_loud() {
    let post = {
        let doc = ProfileDoc::empty_derived("s5c-q-post", Tol::witness());
        let (doc, socket) = socket(doc, 0.5);
        let (doc, post) = spun(doc, &[(0.0, -0.7), (0.1, -0.7), (0.1, -0.3), (0.0, -0.3)]);
        let (doc, post) = slid(
            doc,
            editor_core::Operand::output(socket, 0),
            editor_core::Operand::output(post, 0),
            [0.0; 3],
        );
        let (doc, posted) = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(vec![
                    editor_core::Operand::output(socket, 0).into(),
                    post.into(),
                ]),
            },
        );
        let (doc, b) = ball(doc, 0.52);
        let (doc, _) = place(doc, posted);
        stood(doc, b, &quarter_about_y([0.0; 3]))
    };
    let sunk = {
        let doc = ProfileDoc::empty_derived("s5c-q-dome", Tol::witness());
        let (doc, plate) = spun(doc, &[(0.0, -1.0), (1.0, -1.0), (1.0, 0.0), (0.0, 0.0)]);
        let (doc, dome) = ball(doc, 0.52);
        let (doc, dome) = slid(
            doc,
            editor_core::Operand::output(plate, 0),
            editor_core::Operand::output(dome, 0),
            [0.0, -0.1, 0.0],
        );
        let (doc, domed) = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(vec![
                    editor_core::Operand::output(plate, 0).into(),
                    dome.into(),
                ]),
            },
        );
        let (doc, solid) = spun(doc, &[(0.0, -0.1), (0.8, -0.1), (0.8, 0.9), (0.0, 0.9)]);
        let (doc, cut) = ball(doc, 0.5);
        let (doc, cut) = slid(
            doc,
            editor_core::Operand::output(solid, 0),
            editor_core::Operand::output(cut, 0),
            [0.0, -0.1, 0.0],
        );
        let (doc, block) = insert(
            doc,
            Node::Subtract {
                from: editor_core::Operand::output(solid, 0).into(),
                tool: cut.into(),
            },
        );
        let (doc, _) = place(doc, domed);
        stood(doc, block, &quarter_about_y([0.0; 3]))
    };
    for (label, doc) in [
        ("post in the socket", post),
        ("dome under a sunk block", sunk),
    ] {
        // The rule's own answer: every candidate pair a holding `Gap`
        // over would be taken for, its region asked. The sweep
        // `holds_the_rule` runs over every pair costs a full run of the
        // checks each, which these fixtures make long.
        let [finding] = findings(&doc)
            .try_into()
            .unwrap_or_else(|f: Vec<_>| panic!("{label}: one finding: {f:?}"));
        assert!(
            matches!(finding.overlap, Overlap::Bounded { .. })
                && finding.is_loud()
                && finding.quieting.is_none(),
            "{label}: bounded, loud, and no pair quiets it: {finding:?}"
        );
    }
}

/// **A press fit whose overlap is bounded by a cone is quietable**: a
/// pin of radius 0.505, chamfered to 0.45 at its end, bottoms in a
/// 0.5 bore short of the bore's far end, so its chamfer's cone bounds
/// the overlap beside the two cylinders and the plate's bottom. The
/// cone's reach bounds the regions past the two cylinders, so a `Gap`
/// between the bore and the pin's wall quiets it.
#[test]
fn a_press_fit_ending_in_a_chamfer_is_quietable() {
    // Turned, the pin's seams stand off the bore's; aligned, the fit is
    // `a_fit_is_quieted_alike_wherever_its_seams_lie`'s.
    let doc = chamfered_press(&quarter_about_y([0.0; 3]));
    assert_eq!(holds_the_rule("chamfered press fit", &doc), vec![true]);
}

/// The chamfered press fit of
/// [`a_press_fit_ending_in_a_chamfer_is_quietable`], the pin stood at
/// `pin_at`.
fn chamfered_press(pin_at: &geom_core::RigidMotion<f64>) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("s5c-q-chamfer", Tol::witness());
    let (doc, plate) = spun(doc, &[(0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0)]);
    let (doc, pin) = spun(
        doc,
        &[
            (0.0, -0.5),
            (0.505, -0.5),
            (0.505, 0.6),
            (0.45, 0.655),
            (0.0, 0.655),
        ],
    );
    let (doc, _) = place(doc, plate);
    stood(doc, pin, pin_at)
}

/// Turned by `a` about `y`, then moved by `by`.
fn about_y(a: f64, by: [f64; 3]) -> geom_core::RigidMotion<f64> {
    let (s, c) = a.sin_cos();
    editor_core::test_support::pose([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]], by)
}

/// A tube about `y`: bore 0.5, outer radius 1, `y` from 0 to 1.
fn tube(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    spun(doc, &[(0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0)])
}

/// `inner` stood in `outer`, turned `turn` about their shared `y` and
/// moved up by `up`; `inner_first` assembles it as the first copy.
fn fitted(
    (doc, outer): (ProfileDoc, RecipeNodeId),
    inner: impl FnOnce(ProfileDoc) -> (ProfileDoc, RecipeNodeId),
    (turn, up): (f64, f64),
    inner_first: bool,
) -> ProfileDoc {
    let (doc, inner) = inner(doc);
    let at = about_y(turn, [0.0, up, 0.0]);
    if inner_first {
        place(stood(doc, inner, &at), outer).0
    } else {
        stood(place(doc, outer).0, inner, &at)
    }
}

/// The faces of every pair a holding `Gap` over quiets the one finding
/// of `doc` by, outer then inner, by their names alone.
fn quieted_by(label: &str, doc: &ProfileDoc) -> Vec<[editor_core::StableName; 2]> {
    let [orders] = quieting_orders(label, doc)
        .try_into()
        .unwrap_or_else(|o: Vec<_>| panic!("{label}: one finding: {o:?}"));
    orders
        .into_iter()
        .map(|(outer, inner)| [outer.face, inner.face])
        .collect()
}

/// **The faces of the pair the one finding of `doc` carries**, outer then
/// inner, by name, `None` where it carries none; a `Gap` over the pair as
/// it is written quiets it.
fn carried(label: &str, doc: &ProfileDoc) -> Option<[editor_core::StableName; 2]> {
    let [finding] = findings(doc)
        .try_into()
        .unwrap_or_else(|f: Vec<_>| panic!("{label}: one finding: {f:?}"));
    let pair = finding.quieting?;
    let [outer, inner] = &pair.references;
    let (quieted, assertion) = gap_over(doc, [outer.operand(doc), inner.operand(doc)]);
    assert!(
        findings(&quieted)
            .iter()
            .any(|f| f.quiet == Some(assertion)),
        "{label}: a Gap over the carried pair quiets it"
    );
    Some([pair.outer.face, pair.inner.face])
}

/// **`doc`'s one overlap is quietable, and what rests beside it is said on
/// its own**: the relation of each contact between two copies, loud, that
/// the checks report beside the overlap's finding.
fn rests_beside(label: &str, doc: &ProfileDoc) -> Vec<topo::Relation> {
    assert!(
        carried(label, doc).is_some(),
        "{label}: a contact of its own keeps no overlap loud"
    );
    crate::fixture::rests_said(&report(doc))
        .into_iter()
        .map(|(f, row)| {
            assert_eq!(f.quiet, None, "{label}: nothing speaks for the contact");
            row.relation
        })
        .collect()
}

/// **What rests at a vertex where the same two solids overlap is said with
/// the overlap today**: `doc`'s one overlap holds the touch as evidence,
/// and is loud and carries no pair for it
/// (`work/bypiece/a-rest-at-a-point-where-the-same-two-solids-overlap-is-not-a-contact-of-its-own.md`).
/// A fix makes the row [`rests_beside`]'s. The relations of the contacts
/// that are said beside it.
fn vertices_unsaid_today(label: &str, doc: &ProfileDoc) -> Vec<topo::Relation> {
    let found = findings(doc);
    let [finding] = &found[..] else {
        panic!("{label}: one finding: {found:?}");
    };
    let touch = |e| topo::census_contact_row(e).is_some();
    assert!(
        finding.evidence.iter().any(touch),
        "{label}: the touch is evidence of the overlap: {finding:?}"
    );
    assert!(finding.is_loud(), "{label}: {finding:?}");
    assert!(finding.quieting.is_none(), "{label}: {finding:?}");
    crate::fixture::rests_said(&report(doc))
        .into_iter()
        .map(|(_, row)| row.relation)
        .collect()
}

/// Whether `found` holds, among its evidence, two edges that cross.
fn holds_a_crossing(found: &[InterferenceFinding]) -> bool {
    found.iter().any(|f| {
        f.evidence.iter().any(|e| {
            matches!(
                e,
                topo::ValidationError::UnrecordedContact {
                    contact: topo::CensusContact::EdgeEdgeCross { .. },
                    ..
                }
            )
        })
    })
}

/// **A fit is quieted by the same pairs wherever its seams lie.** The
/// chamfered pin, and a ball of 0.5 pressed 0.03 up a socket of 0.5: with
/// the seams at one azimuth, two of them cross on the overlap's own
/// boundary, which the census records as a touch, and turned they do not.
/// The solids are the same, so every candidate `Gap`, either face first,
/// answers alike at both.
///
/// *Breaks if* a touch on the overlap's boundary keeps a finding loud
/// (`localize`'s `covered`).
#[test]
fn a_fit_is_quieted_alike_wherever_its_seams_lie() {
    let chamfer = |turn| chamfered_press(&about_y(turn, [0.0; 3]));
    let raised = |turn| {
        let doc = ProfileDoc::empty_derived("s5c-q-ball-raised", Tol::witness());
        fitted(socket(doc, 0.5), |doc| ball(doc, 0.5), (turn, 0.03), false)
    };
    for (label, aligned, turned) in [
        ("chamfer", chamfer(0.0), chamfer(1.0)),
        ("ball raised", raised(0.0), raised(1.0)),
    ] {
        assert!(
            holds_a_crossing(&findings(&aligned)),
            "{label}: two seams cross"
        );
        assert!(
            !holds_a_crossing(&findings(&turned)),
            "{label}: turned, none does"
        );
        let (aligned, turned) = (quieted_by(label, &aligned), quieted_by(label, &turned));
        assert!(
            aligned.len() >= 2,
            "{label}: either face first: {aligned:?}"
        );
        assert_eq!(aligned, turned, "{label}: the same pairs quiet it");
    }
}

/// **So it is on every kind of wall, whichever part is assembled first**:
/// a bore's seam crossed by a cone's, a torus's and a sphere's.
#[test]
fn a_seam_crossed_on_any_wall_leaves_the_fit_quietable() {
    type Pin = fn(ProfileDoc) -> (ProfileDoc, RecipeNodeId);
    let cone: Pin = |doc| {
        spun(
            doc,
            &[
                (0.0, -0.5),
                (0.505, -0.5),
                (0.505, 0.6),
                (0.45, 0.655),
                (0.0, 0.655),
            ],
        )
    };
    let torus: Pin = |doc| {
        let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]).into()));
        revolved(
            doc,
            vec![
                ProgramStep::Start(len2([0.0, -0.5]).into()),
                to(0.505, -0.5),
                to(0.505, 0.6),
                ProgramStep::ArcTo(ProgramArcData::Bulge {
                    target: ProgramTarget::Point(len2([0.45, 0.655]).into()),
                    b: scl(0.3),
                }),
                to(0.0, 0.655),
                ProgramStep::LineTo(ProgramTarget::Start),
            ],
        )
    };
    // A nose about `(0, 0.5)`, its arc from the wall up to the axis.
    let sphere: Pin = |doc| {
        let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]).into()));
        let turned = 0.505_f64.atan2(0.1);
        revolved(
            doc,
            vec![
                ProgramStep::Start(len2([0.0, -0.5]).into()),
                to(0.505, -0.5),
                to(0.505, 0.6),
                ProgramStep::ArcTo(ProgramArcData::Bulge {
                    target: ProgramTarget::Point(len2([0.0, 0.5 + 0.505_f64.hypot(0.1)]).into()),
                    b: scl((turned / 4.0).tan()),
                }),
                ProgramStep::LineTo(ProgramTarget::Start),
            ],
        )
    };
    for (label, pin) in [("cone", cone), ("torus", torus), ("sphere", sphere)] {
        for pin_first in [false, true] {
            let at = |turn| {
                let doc = ProfileDoc::empty_derived("s5c-q-seam-walls", Tol::witness());
                fitted(tube(doc), pin, (turn, 0.0), pin_first)
            };
            let label = format!("{label}, pin first {pin_first}");
            let (aligned, turned) = (at(0.0), at(1.0));
            assert!(
                holds_a_crossing(&findings(&aligned)),
                "{label}: two seams cross"
            );
            let pair = carried(&label, &aligned);
            assert!(pair.is_some(), "{label}: quietable, its seams aligned");
            assert_eq!(pair, carried(&label, &turned), "{label}: by the same pair");
        }
    }
}

/// **A seam that crosses a real edge on the overlap leaves the fit
/// quietable**: a ball of 0.5 sunk over a block's edge, its seam turned to
/// the azimuth where the edge enters the ball, and off it.
#[test]
fn a_seam_crossing_a_real_edge_leaves_the_fit_quietable() {
    let c = [0.9, 1.3, 0.3];
    // The block's edge `x = 1, y = 1` enters the ball `half` along `z`
    // from its centre.
    let half = (0.25_f64 - 0.01 - 0.09).sqrt();
    let azimuth = half.atan2(0.1);
    let at = |turn: f64| {
        let doc = ProfileDoc::empty_derived("s5c-q-seam-edge", Tol::witness());
        let (doc, block) = prism(doc, vec![outline(1.0)], 1.0);
        let (doc, b) = ball(doc, 0.5);
        let (doc, _) = place(doc, block);
        stood(doc, b, &about_y(turn - azimuth, c))
    };
    let (crossed, clear) = (at(0.0), at(1.0));
    assert!(
        holds_a_crossing(&findings(&crossed)),
        "the seam crosses the edge"
    );
    let pair = carried("seam on an edge", &crossed);
    assert!(pair.is_some(), "quietable, its seam on the block's edge");
    assert_eq!(pair, carried("seam off the edge", &clear));
}

/// **A seam lying in a plate's top leaves the fit quietable**: a rod of
/// 0.2 lying along `y`, its axis 0.1 over the top, with a foot under it
/// sunk into the plate. The rod's seam is turned to the azimuth where its
/// wall enters the top, so the whole seam lies in the top and its two ends
/// stand on it, and off it; a `Gap` between the top and the foot's
/// underside quiets both. So it is for a rod whose wall is one face, on
/// both sides of its seam. One whose wall is two halves is loud today
/// where their joint lies in the top: the touches are the overlap's, but
/// the census leaves the half above the top undecided against it, and
/// that half bounds no overlap
/// (`work/atrest/an-undecided-pair-off-the-overlap-keeps-a-fit-loud.md`).
/// A fix turns that verdict to `true`.
#[test]
fn a_seam_lying_in_a_face_leaves_the_fit_quietable() {
    let at = |turn: f64, halved: bool| {
        let doc = ProfileDoc::empty_derived("s5c-q-seam-lies", Tol::witness());
        let (doc, block) = prism(doc, vec![outline(1.0)], 1.0);
        let foot = vec![(-0.05, -0.3), (0.05, -0.3), (0.05, 0.3), (-0.05, 0.3)];
        let (doc, foot) = prism(doc, crate::fixture::desc(vec![foot]).loops, 0.3);
        let turn = std::f64::consts::FRAC_PI_6 + turn;
        let (doc, rod, stood) = if halved {
            let (doc, rod) = prism(doc, vec![circle(0.0, 0.0, 0.2).into()], 1.0);
            let (s, c) = turn.sin_cos();
            let lying = editor_core::test_support::pose(
                [[c, 0.0, -s], [-s, 0.0, -c], [0.0, 1.0, 0.0]],
                [0.0, -0.5, 0.35],
            );
            (doc, rod, lying)
        } else {
            let (doc, rod) = spun(doc, &[(0.0, -0.5), (0.2, -0.5), (0.2, 0.5), (0.0, 0.5)]);
            (doc, rod, about_y(turn, [0.0, 0.0, 0.35]))
        };
        let rod = editor_core::Operand::output(rod, 0);
        let (doc, rod) = crate::fixture::against(doc, foot, rod, &stood);
        let (doc, footed) = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(vec![foot.into(), rod.into()]),
            },
        );
        let (doc, _) = place(doc, block);
        in_world(
            doc,
            footed,
            &editor_core::test_support::shift([0.0, 0.0, 0.75]),
        )
        .0
    };
    for halved in [false, true] {
        for (label, turn, touching) in [("in the top", 0.0, 3), ("off the top", 1.0, 0)] {
            let label = format!("seam {label}, halved {halved}");
            let doc = at(turn, halved);
            let touches = findings(&doc)
                .iter()
                .flat_map(|f| &f.evidence)
                .filter_map(topo::census_contact_row)
                .count();
            assert_eq!(touches, touching, "{label}: the seam and its ends");
            let loud_today = halved && touching > 0;
            assert_eq!(carried(&label, &doc).is_none(), loud_today, "{label}");
        }
    }
}

/// **A rod sunk in a block by its seam alone is an overlap a `Gap`
/// quiets**: a rod of 0.2 lying along `y`, out past both sides of the block
/// or ending over it, its axis 0.1 over the top, and turned so that its seam
/// lies in the top, or off it. Red if the seam's touch reads no side, or
/// its unread ends hide it: then nothing decides that the two overlap.
#[test]
fn a_rod_whose_seam_alone_meets_the_top_is_quietable() {
    let at = |half: f64, turn: f64| {
        let doc = ProfileDoc::empty_derived("s5c-q-seam-alone", Tol::witness());
        let (doc, block) = prism(doc, vec![outline(1.0)], 1.0);
        let (doc, rod) = spun(doc, &[(0.0, -half), (0.2, -half), (0.2, half), (0.0, half)]);
        let (doc, _) = place(doc, block);
        let turn = std::f64::consts::FRAC_PI_6 + turn;
        stood(doc, rod, &about_y(turn, [0.0, 0.0, 1.1]))
    };
    for half in [1.5, 0.5] {
        let pair = carried("seam in the top", &at(half, 0.0));
        assert!(pair.is_some(), "±{half}: quietable, its seam in the top");
        assert_eq!(pair, carried("seam off the top", &at(half, 1.0)), "±{half}");
    }
}

/// How the arm of [`press_with_arm`] meets the plate's corner edge.
#[derive(Clone, Copy, Debug)]
enum Arm {
    /// Its ridge rests across the edge, outside the plate.
    Resting,
    /// Its ridge stands clear of the plate.
    Clear,
    /// Its ridge crosses the edge and runs on into the plate.
    Sunk,
}

/// A press fit (a 0.505 pin through a 0.5 bore in a plate), the pin
/// carrying an arm over the plate and down past its corner, where it ends
/// in a ridge that crosses the plate's upright edge `x = 1, y = 1` halfway
/// up as `arm` says. The edge's two faces and the arm's hold no curve, so
/// the census decides all that they meet at.
fn press_with_arm(arm: Arm) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("s5c-q-arm", Tol::witness());
    let polygon = |points| crate::fixture::desc(vec![points]).loops;
    let square = |lo: f64, hi: f64| polygon(vec![(lo, lo), (hi, lo), (hi, hi), (lo, hi)]);
    let (doc, plate) = prism(doc, vec![outline(1.0), circle(0.0, 0.0, 0.5).into()], 1.0);
    let (doc, pin) = prism(doc, vec![circle(0.0, 0.0, 0.505).into()], 1.9);
    let (doc, bar) = prism(doc, square(-0.6, 1.5), 0.5);
    let (doc, post) = prism(doc, square(1.1, 1.5), 1.3);
    let (doc, ridge) = prism(doc, polygon(vec![(0.0, 0.0), (0.2, 0.3), (-0.2, 0.3)]), 0.8);
    // The ridge widens along `m`, a bearing about the upright, and its line
    // runs square to it: along the plate's corner at 45 degrees, into the
    // plate at 105.
    let (bearing, off) = match arm {
        Arm::Resting => (45.0_f64, 0.0),
        Arm::Clear => (45.0, 0.05),
        Arm::Sunk => (105.0, 0.0),
    };
    let (sin, cos) = bearing.to_radians().sin_cos();
    let (m, n) = ([cos, sin, 0.0], [-sin, cos, 0.0]);
    // The pin's own frame stands 0.5 under the plate's.
    let ridge_at = editor_core::test_support::pose(
        [[0.0, 0.0, 1.0], m, n],
        [
            1.0 + off * m[0] - 0.4 * n[0],
            1.0 + off * m[1] - 0.4 * n[1],
            1.0,
        ],
    );
    let (doc, bar) = slid(doc, pin, bar, [0.0, 0.0, 1.65]);
    let (doc, post) = slid(doc, pin, post, [0.0, 0.0, 0.6]);
    let (doc, ridge) = crate::fixture::against(doc, pin, ridge, &ridge_at);
    let (doc, armed) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![pin.into(), bar.into(), post.into(), ridge.into()]),
        },
    );
    let (doc, _) = place(doc, plate);
    in_world(
        doc,
        armed,
        &editor_core::test_support::shift([0.0, 0.0, -0.5]),
    )
    .0
}

/// **A touch off the overlap is a finding of its own, and one on another
/// overlap is that overlap's.** The pin's arm resting across the plate's
/// edge touches it at a point no assertion over the bore speaks for: the
/// contact is said, loud, and the fit carries its pair as it does with the
/// arm stood clear. Sunk into the plate, the
/// ridge crosses the edge on the boundary of a second overlap, which no
/// opposed pair bounds: that finding is loud and carries none, and the
/// press beside it carries its own.
///
/// *Breaks if* the contact goes unsaid beside the fit (the first case), or
/// a touch on one overlap keeps another's finding loud (the last).
#[test]
fn a_crossing_is_spoken_for_only_on_an_overlap() {
    let verdicts = |arm| {
        let found = findings(&press_with_arm(arm));
        assert_eq!(
            holds_a_crossing(&found),
            matches!(arm, Arm::Sunk),
            "{arm:?}: whether a crossing is the overlap's evidence"
        );
        let mut quietable: Vec<bool> = found
            .iter()
            .map(|f| {
                assert!(f.is_loud(), "{arm:?}: nothing is asserted");
                f.quieting.is_some()
            })
            .collect();
        quietable.sort_unstable();
        quietable
    };
    for (arm, contacts) in [
        (Arm::Resting, vec![topo::Relation::OnCarrier]),
        (Arm::Clear, vec![]),
    ] {
        let label = format!("{arm:?}");
        assert_eq!(
            rests_beside(&label, &press_with_arm(arm)),
            contacts,
            "{label}"
        );
        assert_eq!(verdicts(arm), [true]);
    }
    assert_eq!(verdicts(Arm::Sunk), [false, true]);
}

/// **Two pins in two bores of one pair are not quietable, and refuse at
/// no severity.** Each overlap's undecided curved pairs lie on the other's
/// overlap, which no assertion over the one speaks for (`covered`).
#[test]
fn two_press_fits_between_one_pair_are_not_quietable() {
    let doc = ProfileDoc::empty_derived("s5c-q-two", Tol::witness());
    let (doc, plate) = prism(
        doc,
        vec![
            outline(1.0),
            circle(-0.5, 0.0, 0.2).into(),
            circle(0.5, 0.0, 0.2).into(),
        ],
        1.0,
    );
    let (doc, left) = prism(doc, vec![circle(-0.5, 0.0, 0.205).into()], 2.0);
    let (doc, right) = prism(doc, vec![circle(0.5, 0.0, 0.205).into()], 2.0);
    let (doc, right) = slid(doc, left, right, [0.0, 0.0, 0.0]);
    let (doc, pins) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![left.into(), right.into()]),
        },
    );
    let (doc, _) = place(doc, plate);
    let (doc, _) = in_world(
        doc,
        pins,
        &editor_core::test_support::shift([0.0, 0.0, -0.5]),
    );
    let quietable = holds_the_rule("two press fits", &doc);
    assert_eq!(quietable, vec![false; 2]);
}

/// The press fit of [`crate::intent_s5_b_interference::bore_and_pin`],
/// the plate and the pin both stood at `pose` (the pin 0.5 down the
/// plate's axis first): `(doc, plate copy, pin copy, bore, pin wall)`.
fn tilted_press(
    pin_r: f64,
    pose: geom_core::linalg::Affine3<f64>,
) -> (
    ProfileDoc,
    RecipeNodeId,
    RecipeNodeId,
    editor_core::StableName,
    editor_core::StableName,
) {
    use crate::fixture::{fname, piece};
    use geom_core::linalg::{Affine3, Mat3, Vec3};
    let doc = ProfileDoc::empty_derived("s5c-q-tilted", Tol::witness());
    let (doc, plate) = prism(doc, vec![outline(1.0), circle(0.0, 0.0, 0.5).into()], 1.0);
    let (doc, pin) = prism(doc, vec![circle(0.0, 0.0, pin_r).into()], 2.0);
    let (doc, p) = in_world(
        doc,
        plate,
        &geom_core::test_support::rigid(&pose, Tol::witness()),
    );
    let down = Affine3::from_parts(Mat3::identity(), Vec3::new(0.0, 0.0, -0.5));
    let (doc, q) = in_world(
        doc,
        pin,
        &geom_core::test_support::rigid(&(pose * down), Tol::witness()),
    );
    let lateral = |doc: &ProfileDoc, node, l| {
        fname(
            node,
            editor_core::RoleSeg::Lateral(piece(doc, node, l, 0).into()),
        )
    };
    let (bore, wall) = (lateral(&doc, plate, 1), lateral(&doc, pin, 0));
    (doc, p, q, bore, wall)
}

/// **A press fit tilted off every axis is quiet under its `Gap`, as at
/// the identity, and the quieting rule decides its axes through the
/// funnel.** Turned and moved, the bore's and the pin's axes agree only
/// to rounding, so whether they are parallel is a decision at the band
/// (`geom_brep::PoseRead::AxesParallel`, the gap's pose), not an exact
/// comparison, and so is whether the pin lies inside the bore
/// (`geom_brep::PoseRead::RoundSide`). The bore and the pin are opposed, so the gap reads
/// −0.005 in either role order, and `Gap ≤ −0.001` holds and quiets it at
/// both poses, the bore first or the pin.
///
/// *Breaks if* the facing is read off the axes raw (the tilted fit stays
/// loud, or no verdict is recorded under a site).
#[test]
fn a_tilted_press_fit_is_quiet_and_its_axes_are_decided_in_band() {
    use geom_core::linalg::{Affine3, Mat3, Vec3};
    let tilt = Affine3::from_parts(
        Mat3::rotation_about(Vec3::new(0.3, -1.0, 0.7), 0.83),
        Vec3::new(1.7, -2.2, 0.9),
    );
    let identity = Affine3::from_parts(Mat3::identity(), Vec3::new(0.0, 0.0, 0.0));
    for (pose_name, pose) in [("identity", identity), ("tilt", tilt)] {
        let (doc, p, q, bore, wall) = tilted_press(0.505, pose);
        let [loud] = findings(&doc)
            .try_into()
            .unwrap_or_else(|f: Vec<_>| panic!("{pose_name}: one finding: {f:?}"));
        assert!(
            loud.is_loud() && loud.quieting.is_some(),
            "{pose_name}: {loud:?}"
        );
        for (why, outer, inner, quiets) in [
            ("bore first", (p, bore.clone()), (q, wall.clone()), true),
            ("pin first", (q, wall.clone()), (p, bore.clone()), true),
        ] {
            let (doc, assertion) = crate::intent_s5_b_interference::gap_at_copies(
                doc.clone(),
                outer,
                inner,
                AssertionRelation::AtMost,
                -0.001,
            );
            let bracket = geom_core::k_stats::Bracket::open();
            let [finding] = findings(&doc)
                .try_into()
                .unwrap_or_else(|f: Vec<_>| panic!("{pose_name} {why}: one finding: {f:?}"));
            let recorded = bracket.finish();
            assert_eq!(
                finding.quiet == Some(assertion),
                quiets,
                "{pose_name} {why}: {finding:?}"
            );
            if quiets {
                for (site, sign) in [
                    (
                        geom_brep::PoseRead::AxesParallel.erased(),
                        geom_core::Sign::Zero,
                    ),
                    (
                        geom_brep::PoseRead::RoundSide.erased(),
                        geom_core::Sign::Negative,
                    ),
                ] {
                    assert!(
                        recorded
                            .verdicts
                            .iter()
                            .any(|v| v.predicate == site && v.sign == sign),
                        "{pose_name}: {site} decided the pin in the bore, {sign:?}"
                    );
                }
            }
        }
    }
}

/// A prism over the `(x, z)` polygon `points`, 0.6 long; [`upright`]
/// stands it with its length along `y`, from -0.3 to 0.3.
fn section(doc: ProfileDoc, points: &[(f64, f64)]) -> (ProfileDoc, RecipeNodeId) {
    let points = points.iter().rev().map(|&(x, z)| (x, -z)).collect();
    prism(doc, crate::fixture::desc(vec![points]).loops, 0.6)
}

/// Where [`section`]'s prism stands.
fn upright() -> geom_core::RigidMotion<f64> {
    editor_core::test_support::pose(
        [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]],
        [0.0, -0.3, 0.0],
    )
}

/// **A touch on the overlap's edge that is no part of it is a finding of
/// its own.** One part is a foot sunk 0.1 into a plate and, beside
/// it, a wedge whose edge rests on the plate's top along the line where
/// the foot's side enters it. A bridge over both makes the part one
/// pinched solid: the edge is a contact of its own there too, and its two
/// ends are said with the overlap today ([`vertices_unsaid_today`]). Without
/// the bridge the part is two solids. The wedge stands wholly
/// above the top, and none of its faces bounds the overlap (D10
/// `[assertions]`: "a touch of cells bounding those"), so a `Gap` between
/// the top and the foot's underside quiets the overlap and says nothing of
/// the wedge's contact, which stands loud beside it.
///
/// *Breaks if* a touch on an overlap's edge is taken for part of it,
/// whatever cells it is of.
#[test]
fn a_wedge_resting_beside_a_sunk_foot_is_a_contact_of_its_own() {
    for bridged in [false, true] {
        let doc = ProfileDoc::empty_derived("s5c-q-wedge", Tol::witness());
        let (doc, plate) = prism(doc, vec![outline(1.0)], 1.0);
        let (doc, foot) = section(doc, &[(-0.5, 0.9), (0.0, 0.9), (0.0, 1.5), (-0.5, 1.5)]);
        let (doc, wedge) = section(doc, &[(0.0, 1.0), (0.4, 1.2), (0.2, 1.5)]);
        let (mut doc, wedge) = slid(doc, foot, wedge, [0.0; 3]);
        let mut members = vec![foot.into(), wedge.into()];
        if bridged {
            let (d, bridge) = section(doc, &[(-0.5, 1.4), (0.6, 1.4), (0.6, 1.6), (-0.5, 1.6)]);
            let (d, bridge) = slid(d, foot, bridge, [0.0; 3]);
            members.push(bridge.into());
            doc = d;
        }
        let (doc, part) = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(members),
            },
        );
        let (doc, _) = place(doc, plate);
        let (doc, _) = in_world(doc, part, &upright());
        let label = format!("bridged {bridged}");
        if bridged {
            // The edge is said, and its two ends are not.
            let said = vertices_unsaid_today(&label, &doc);
            assert_eq!(said, [topo::Relation::OnCarrier], "{label}");
            continue;
        }
        let contacts = rests_beside(&label, &doc);
        // Its edge, and the edge's two ends.
        assert_eq!(contacts, [topo::Relation::OnCarrier; 3], "{label}");
    }
}

/// **A face resting inside the overlap's rim is a finding of its own**: a
/// block sunk 0.1 into a plate, its underside recessed by the same 0.1,
/// so that the recess's floor lies against the plate's top with the
/// overlap all round it. The floor's contact stands loud beside the
/// overlap, which a `Gap` quiets.
///
/// *Breaks if* two faces lying against each other go unsaid.
#[test]
fn a_face_resting_inside_the_overlaps_rim_is_a_contact_of_its_own() {
    let doc = ProfileDoc::empty_derived("s5c-q-recess", Tol::witness());
    let (doc, plate) = prism(doc, vec![outline(1.0)], 1.0);
    let (doc, block) = prism(doc, vec![outline(0.6)], 0.6);
    let (doc, tool) = prism(doc, vec![outline(0.3)], 0.4);
    let (doc, tool) = slid(doc, block, tool, [0.0, 0.0, -0.3]);
    let plain = |n| editor_core::BodyRead::plain(editor_core::Operand::Node(n));
    let (doc, block) = insert(
        doc,
        Node::Subtract {
            from: plain(block),
            tool: Bodies::spelled(vec![plain(tool)]),
        },
    );
    let (doc, _) = place(doc, plate);
    let (doc, _) = in_world(
        doc,
        block,
        &editor_core::test_support::shift([0.0, 0.0, 0.9]),
    );
    let contacts = rests_beside("recess", &doc);
    assert_eq!(contacts, [topo::Relation::SameOpposite]);
}

/// **A corner resting beside a sunk one is a finding of its own.** One
/// block is sunk 0.1 into a plate; a second meets it along an upright
/// line from the plate's top up, and rises from its lowest corner there.
/// A bridge over both makes one pinched solid, whose contact is said with
/// the overlap today ([`vertices_unsaid_today`]). The corner touches the top
/// at the overlap's own vertex, and it is no part of the overlap: its
/// contact stands loud beside it.
///
/// *Breaks if* a vertex is placed by its point alone.
#[test]
fn a_corner_resting_beside_a_sunk_block_is_a_contact_of_its_own() {
    let plain = |n| editor_core::BodyRead::plain(editor_core::Operand::Node(n));
    let boxed = |doc, x: (f64, f64), h| {
        let points = vec![(x.0, x.0), (x.1, x.0), (x.1, x.1), (x.0, x.1)];
        prism(doc, crate::fixture::desc(vec![points]).loops, h)
    };
    for bridged in [false, true] {
        let doc = ProfileDoc::empty_derived("s5c-q-corner", Tol::witness());
        let (doc, plate) = prism(doc, vec![outline(1.0)], 1.0);
        let (doc, near) = boxed(doc, (-0.5, 0.0), 0.6);
        let (doc, far) = boxed(doc, (0.0, 0.5), 0.7);
        let (doc, tool) = boxed(doc, (-1.5, 1.5), 1.0);
        let (doc, far) = slid(doc, near, far, [0.0, 0.0, -0.1]);
        // The half space under a plane through the corner, rising at 30
        // degrees along the diagonal away from the sunk block.
        let r = 0.5_f64.sqrt();
        let (s, c) = std::f64::consts::FRAC_PI_6.sin_cos();
        let up = [-r * s, -r * s, c];
        let under = editor_core::test_support::pose(
            [[r * c, r * c, s], [-r, r, 0.0], up],
            [-up[0], -up[1], 0.1 - up[2]],
        );
        let (doc, tool) = crate::fixture::against(doc, near, tool, &under);
        let (mut doc, far) = insert(
            doc,
            Node::Subtract {
                from: plain(far),
                tool: Bodies::spelled(vec![plain(tool)]),
            },
        );
        let mut members = vec![plain(near), plain(far)];
        if bridged {
            let (d, bridge) = boxed(doc, (-0.5, 0.5), 0.2);
            let (d, bridge) = slid(d, near, bridge, [0.0, 0.0, 0.5]);
            members.push(plain(bridge));
            doc = d;
        }
        let (doc, part) = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(members),
            },
        );
        let (doc, _) = place(doc, plate);
        let (doc, _) = in_world(
            doc,
            part,
            &editor_core::test_support::shift([0.0, 0.0, 0.9]),
        );
        let label = format!("bridged {bridged}");
        if bridged {
            assert_eq!(vertices_unsaid_today(&label, &doc), [], "{label}");
            continue;
        }
        let contacts = rests_beside(&label, &doc);
        assert_eq!(contacts, [topo::Relation::OnCarrier], "{label}");
    }
}

/// `part` stood at `turn` about `y` in the tube of bore 0.5 and outer radius
/// 1 whose top, at `y = 1`, is chamfered from 0.8 out to its rim at
/// `(1, rim)`: the document.
fn in_a_chamfered_tube(rim: f64, turn: f64, part: &[(f64, f64)]) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("s5c-q-rims", Tol::witness());
    let (doc, tube) = spun(
        doc,
        &[(0.5, 0.0), (1.0, 0.0), (1.0, rim), (0.8, 1.0), (0.5, 1.0)],
    );
    let (doc, part) = spun(doc, part);
    let (doc, _) = place(doc, tube);
    stood(doc, part, &about_y(turn, [0.0; 3]))
}

/// The disc sunk 0.1 into that tube's top, flaring from 1 at its underside.
const DISC: [(f64, f64); 4] = [(0.0, 0.9), (1.0, 0.9), (1.1, 1.5), (0.0, 1.5)];

/// **A disc sunk 0.1 into a chamfered tube's top is quietable**, by one pair
/// at any turn: the overlap lies between the tube's top and the disc's
/// underside. The disc's flared wall bounds no overlap, and the census
/// decides it apart from the bore and the top by their distance from the
/// axis, and from the chamfer, whose distances from it meet the wall's at 1,
/// off the chamfer's own line.
///
/// *Breaks if* the census leaves one of the three undecided.
#[test]
fn a_disc_sunk_in_a_chamfered_top_is_quietable() {
    let pairs = [0.0, 1.0].map(|turn| {
        let label = format!("turned {turn}");
        carried(&label, &in_a_chamfered_tube(0.85, turn, &DISC))
    });
    assert!(pairs[0].is_some(), "quietable");
    assert_eq!(pairs[0], pairs[1], "by one pair at each turn");
}

/// **With the disc's lower rim on the chamfer's it is loud today**: the run
/// of two rims is placed on no overlap
/// (`work/atrest/a-fit-whose-rims-coincide-along-a-curve-is-never-quietable.md`).
/// A fix turns the verdict to `true`.
#[test]
fn a_disc_whose_rim_lies_on_the_chamfers_is_loud_today() {
    let doc = in_a_chamfered_tube(0.9, 1.0, &DISC);
    assert_eq!(carried("rims coincide", &doc), None);
}

/// A plug of radius 0.6 sunk 0.1 into that tube's top, which the chamfer does
/// not reach, with a lip whose ridge, about the chamfer's middle
/// `(0.9, 0.925)`, stands `off` it square to it: the findings.
fn ridge_over_a_chamfer(off: f64) -> Vec<InterferenceFinding> {
    let plug = [
        (0.0, 0.9),
        (0.6, 0.9),
        (0.6, 1.05),
        (0.85, 1.05),
        (0.9, 0.925 + off / 0.8),
        (1.2, 1.05),
        (1.2, 1.5),
        (0.0, 1.5),
    ];
    findings(&in_a_chamfered_tube(0.85, 1.0, &plug))
}

/// **A chamfer touched away from the fit keeps it loud.** Clear of the
/// chamfer, by a hundred tolerances too, the plug's fit is quietable
/// ([`ridge_over_a_chamfer`]). Nearer than the pads two faces are read apart
/// by, and grazing the chamfer, it is not: the ridge's faces bound no
/// overlap and the census does not clear them. Between the band and the
/// pads only the faces are undecided, since an edge is read clear past the
/// band.
///
/// *Breaks if* the census clears a pair on a gap inside its pads, or
/// `localize` passes an undecided pair that bounds no overlap.
#[test]
fn a_chamfer_touched_away_from_the_fit_keeps_it_loud() {
    let eps = Tol::witness().eps();
    for (label, off, quietable) in [
        ("clear", 1e-2, true),
        ("a hair clear", 1e2 * eps, true),
        ("past the band, within the pads", 15.0 * eps, false),
        ("in the band", 4.0 * eps, false),
        ("grazing", 0.0, false),
    ] {
        let found = ridge_over_a_chamfer(off);
        let [finding] = &found[..] else {
            panic!("{label}: one overlap: {found:?}");
        };
        assert_eq!(
            finding.quieting.is_some(),
            quietable,
            "{label}: {finding:?}"
        );
    }
}

/// **A chamfer entered away from the fit keeps both overlaps loud**: a
/// skirt round the plug of [`ridge_over_a_chamfer`], its inner corner 0.01
/// into the chamfer's middle, has an overlap of its own there, whose faces
/// do not bound the plug's, and neither finding carries a pair.
///
/// *Breaks if* `localize` passes an undecided pair that bounds no overlap.
#[test]
fn a_chamfer_entered_away_from_the_fit_keeps_both_overlaps_loud() {
    let plug = [
        (0.0, 0.9),
        (0.6, 0.9),
        (0.6, 1.05),
        (0.9, 1.05),
        (0.9, 0.915),
        (1.1, 0.915),
        (1.1, 1.5),
        (0.0, 1.5),
    ];
    let found = findings(&in_a_chamfered_tube(0.85, 1.0, &plug));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().all(|f| f.quieting.is_none()), "{found:?}");
}

/// **A flat lip hung round the chamfer leaves the fit quietable**: a plug as
/// [`ridge_over_a_chamfer`]'s, its lip ending in a
/// ring at `y = 0.95` from 0.9 outward, 0.02 off the chamfer. The ring and
/// the wall inside it are each apart from the chamfer off the chamfer's own
/// line alone.
///
/// *Breaks if* a ring is read about an axis as the disc its rim bounds, or a
/// cylinder's wall off a cone's line as its solid.
#[test]
fn a_flat_lip_round_a_chamfer_leaves_the_fit_quietable() {
    let lipped = [
        (0.0, 0.9),
        (0.6, 0.9),
        (0.6, 1.05),
        (0.9, 1.05),
        (0.9, 0.95),
        (1.2, 0.95),
        (1.2, 1.5),
        (0.0, 1.5),
    ];
    let doc = in_a_chamfered_tube(0.85, 1.0, &lipped);
    assert!(carried("flat lip", &doc).is_some(), "quietable");
}
