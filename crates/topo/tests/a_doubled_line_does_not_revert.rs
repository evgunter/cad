//! **A body with two distinct edges on one line does not revert, and no
//! door that reverts hands one back.**
//!
//! The split's one-end slit (a box less a trench whose keel lies in the
//! plane, the piece above the plane) carries the keel on its section
//! face as two coincident edges, floor | wall a and wall b | floor, each
//! bounding the material wedge between the floor and one wall. Its
//! complement pairs the same four sheets differently: the floor runs
//! flat across the line and the two walls meet in one crease. Reversing
//! each face's side alone leaves each edge bounding `2π` less its own
//! wedge, the two overlapping, and a ∖ result built that way passed
//! tiers 1, 2, 3 and 3′.
//!
//! Every row runs at every pose; the slit runs from `MEET` to [`OPEN`].
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::meeting::{MEET, Pose, at, posed_box, posed_boxes, poses};
use common::split_plane;
use geom_core::{Point3, Tol, Vec3};
use topo::{
    AtRestBody, Backing, Body, BooleanError, BooleanResult, Cell, CensusContact, Cited, Cites,
    Contact, ContactRecords, EdgeKey, LineWedgeFault, Operand, RevertError, SplitPart,
    ValidationError, VoidContainment, VoidEvidence, VoidInsertError, insert_void, split, subtract,
    validate_geometric, validate_pseudomanifold,
};

fn t() -> Tol {
    Tol::witness()
}

/// The slit's open end, where the trench leaves the box.
const OPEN: [f64; 3] = [4.0, 1.0, 1.0];

/// The piece of the box less the trench above the plane through the
/// keel, at `pose`: the split's one-end slit.
fn slit_body(pose: &Pose) -> AtRestBody<f64> {
    use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
    let tol = t();
    let prism = |what: &str, profile: &[(f64, f64)], span: (f64, f64), axis_x: bool| {
        let mut b = Body::<f64>::new();
        if axis_x {
            prism_ops(
                &mut b,
                profile,
                span,
                |a, c, h| pose.at([h, a, c]),
                FaceGeometry::Certified,
                tol,
            );
        } else {
            prism_ops(
                &mut b,
                profile,
                span,
                |x, y, z| pose.at([x, y, z]),
                FaceGeometry::Certified,
                tol,
            );
        }
        describe_as_intersections(&mut b, tol);
        finished(what, b, tol)
    };
    let block = prism(
        "the box",
        &[(0.0, -1.0), (4.0, -1.0), (4.0, 3.0), (0.0, 3.0)],
        (0.0, 2.0),
        false,
    );
    let trench = prism(
        "the trench",
        &[(1.0, 1.0), (1.6, 3.0), (0.4, 3.0)],
        (1.5, 4.5),
        true,
    );
    let BooleanResult::Body(cut) = subtract(&block, &trench, tol)
        .unwrap_or_else(|e| panic!("{}: the box less the trench: {e:?}", pose.label))
    else {
        panic!("{}: the box less the trench is empty", pose.label);
    };
    let o = pose.at(MEET);
    let n = pose.at([MEET[0], MEET[1], MEET[2] + 1.0]) - o;
    let r = split(
        &cut.body,
        &split_plane(o, Vec3::new(n.x, n.y, n.z), tol),
        tol,
    )
    .unwrap_or_else(|e| panic!("{}: the split: {e:?}", pose.label));
    let SplitPart::Body(above) = r.above else {
        panic!("{}: nothing above the plane", pose.label);
    };
    above
}

/// Whether `edge` of `body` runs between the points of `MEET` and
/// [`OPEN`] at `pose`: one of the keel's edges.
fn on_the_keel(body: &Body<f64>, pose: &Pose, edge: EdgeKey) -> bool {
    let near = |p: Point3<f64>, q: [f64; 3]| p.distance(pose.at(q)) < 1e-9;
    let (v0, v1) = body.edge_vertices(edge).unwrap();
    let ends = [v0, v1].map(|v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap());
    ends.iter().any(|&e| near(e, MEET)) && ends.iter().any(|&e| near(e, OPEN))
}

/// The keel's two edges of `body` at `pose`.
fn keel(what: &str, body: &Body<f64>, pose: &Pose) -> [EdgeKey; 2] {
    let edges: Vec<_> = body
        .edges()
        .map(|(k, _)| k)
        .filter(|&k| on_the_keel(body, pose, k))
        .collect();
    let [a, b] = edges[..] else {
        panic!("{what}: the keel is two edges: {edges:?}");
    };
    [a, b]
}

/// **The slit body's one record is its keel's**: the edge–edge pair of
/// [`keel`], citing a decision of the split that built it. Its
/// citations.
fn the_keels_record(what: &str, body: &AtRestBody<f64>, pose: &Pose) -> Cites {
    let [a, b] = keel(what, body, pose);
    let [row] = body.records().rows() else {
        panic!("{what}: one record, the keel's: {:?}", body.records());
    };
    assert_eq!(
        row.cells(),
        [Cell::Edge(a.min(b)), Cell::Edge(a.max(b))],
        "{what}: the record is the keel's"
    );
    assert!(
        row.cites.iter().all(|c| matches!(c, Backing::Decided(_))),
        "{what}: the keel's record cites the split's own decision: {:?}",
        row.cites
    );
    row.cites.clone()
}

/// Asserts `refusal` names the slit: both its edges of `body` run
/// between the points of `MEET` and [`OPEN`] at `pose`.
fn names_the_slit(what: &str, body: &Body<f64>, pose: &Pose, refusal: &RevertError) {
    let RevertError::CoincidentEdges { edges, .. } = refusal else {
        panic!("{what}: a line's refusal, got {refusal:?}");
    };
    for &edge in edges {
        assert!(
            on_the_keel(body, pose, edge),
            "{what}: {edge:?} is not the keel"
        );
    }
}

/// **The slit body is legal and does not revert.** It holds the keel's
/// record, tiers 3 and 3′ pass it over that record, and `revert`
/// refuses it naming the keel's two edges.
#[test]
fn the_split_slit_body_is_legal_and_refuses_to_revert() {
    for pose in poses() {
        let what = pose.label;
        let body = slit_body(&pose);
        the_keels_record(what, &body, &pose);
        assert_eq!(validate_geometric(&body, t()), Ok(()), "{what}: tier 3");
        assert_eq!(
            validate_pseudomanifold(&body, body.records(), t()),
            Ok(()),
            "{what}: tier 3′"
        );
        let refusal = body
            .revert()
            .err()
            .unwrap_or_else(|| panic!("{what}: the slit body reverted"));
        names_the_slit(what, &body, &pose, &refusal);
    }
}

/// **∖ refuses a tool whose kept part holds the slit, at every door that
/// reverts it, and answers where the slit is discarded.**
///
/// - A slab `z ∈ [0, 1.5]` round the slit body keeps its floor whole:
///   the seamed finish reverts it.
/// - The same slab ending at `x = 3` cuts the slit across, keeping its
///   first 1.5 units.
/// - A box round the whole slit body keeps it as a cavity: the void door
///   reverts it.
/// - A slab `z ∈ [1.5, 3]` keeps only the slit body's top, whose revert
///   is sound: the slab's 54 less the top's `8 − 2.5 · ½ · 0.6 · (1 − ¼)`.
#[test]
fn subtracting_a_slit_tool_refuses_where_it_keeps_the_slit() {
    for pose in poses() {
        let tool = slit_body(&pose);
        // The result gate reads the seamed result's wedges on the line;
        // the containment fallback reads the cavity's line, which nothing
        // joins.
        for (what, slab, seamed) in [
            (
                "the slab under the top",
                [(-1.0, 5.0), (-2.0, 4.0), (0.0, 1.5)],
                true,
            ),
            (
                "the slab across the slit",
                [(-1.0, 3.0), (-2.0, 4.0), (0.0, 1.5)],
                true,
            ),
            (
                "the box round it",
                [(-1.0, 5.0), (-2.0, 4.0), (0.0, 3.0)],
                false,
            ),
        ] {
            let what = format!("{}, {what}", pose.label);
            let a = posed_box(&what, slab, &pose, t());
            match (subtract(&a, &tool, t()), seamed) {
                (
                    Err(BooleanError::LineWedges {
                        fault: LineWedgeFault::Overlap { .. },
                        ..
                    }),
                    true,
                )
                | (
                    Err(BooleanError::Revert {
                        operand: Operand::B,
                        source: RevertError::CoincidentEdges { .. },
                    }),
                    false,
                ) => {}
                (other, _) => panic!("{what}: {other:?}, not the revert's refusal"),
            }
        }
        let what = format!("{}, the slab over the slit", pose.label);
        let a = posed_box(&what, [(-1.0, 5.0), (-2.0, 4.0), (1.5, 3.0)], &pose, t());
        let BooleanResult::Body(r) =
            subtract(&a, &tool, t()).unwrap_or_else(|e| panic!("{what}: {e:?}"))
        else {
            panic!("{what}: empty");
        };
        let v = topo::test_support::pinned_volume("the measured body", &r.body, t()).volume;
        let closed = 54.0 - (8.0 - 2.5 * 0.5 * 0.6 * 0.75);
        assert!(
            (v - closed).abs() < 1e-9,
            "{what}: volume {v}, closed form {closed}"
        );
        assert_eq!(validate_geometric(&r.body, t()), Ok(()), "{what}: tier 3");
    }
}

/// **The void door refuses a slit cavity before writing.** The
/// destination is untouched, bit for bit.
#[test]
fn a_slit_cavity_refuses_before_the_destination_is_written() {
    for pose in poses() {
        let what = pose.label;
        let cavity = slit_body(&pose);
        let mut dst =
            posed_box(what, [(-1.0, 5.0), (-2.0, 4.0), (0.0, 3.0)], &pose, t()).into_body();
        let before = format!("{dst:?}");
        let (solid, _) = dst.solids().next().unwrap();
        let evidence = VoidEvidence {
            shells: cavity
                .shells()
                .map(|(s, _)| (s, VoidContainment::Probed(topo::SolidContainment::In)))
                .collect(),
        };
        let refusal = match insert_void(&mut dst, solid, cavity.clone().into_body(), &evidence) {
            Err(VoidInsertError::Revert(refusal)) => refusal,
            other => panic!("{what}: {other:?}, not the revert's refusal"),
        };
        names_the_slit(what, &cavity, &pose, &refusal);
        assert_eq!(format!("{dst:?}"), before, "{what}: the destination moved");
    }
}

/// **A pinch of two bricks of unequal heights does not revert through
/// ∖ either.** Bricks over quadrants 1 and 3 touch along the z-axis,
/// the first to `z = 1.5`, the second to `z = 1.25`: the touch is a
/// partial collinear overlap whose upper bound is the second brick's
/// vertex on the first's edge, not one point key. `B − pinch`, with `B`
/// the box `[−0.5, 0.5]² × [0, 1]`, keeps the touch inside `B`, where
/// the complement pairs the two bricks' faces across them; the reversed
/// pair would bound 270° each, and ∖ refuses.
#[test]
fn a_pinch_of_unequal_bricks_refuses_its_revert_through_subtract() {
    for pose in poses() {
        let what = pose.label;
        let q1 = posed_box(what, [(0.0, 1.0), (0.0, 1.0), (0.5, 1.5)], &pose, t());
        let q3 = posed_box(what, [(-1.0, 0.0), (-1.0, 0.0), (0.5, 1.25)], &pose, t());
        let BooleanResult::Body(pinch) = topo::union(&q1, &q3, t()).unwrap() else {
            panic!("{what}: the pinch is empty");
        };
        let b = posed_box(what, [(-0.5, 0.5), (-0.5, 0.5), (0.0, 1.0)], &pose, t());
        match subtract(&b, &pinch.body, t()) {
            Err(BooleanError::LineWedges {
                fault: LineWedgeFault::Overlap { .. },
                ..
            }) => {}
            other => panic!("{what}: B − pinch: {other:?}, not the overlap's refusal"),
        }
    }
}

/// **Two edges of the tool that are nearly parallel and stand apart
/// are not a near-coincidence.** A prism over the profile `(0, 0)`,
/// `(2, 2)`, `(2, 3)`, `(0, 1 + η)` has two diagonals about 0.7 apart
/// whose turn, `η` over the profile, reads in band at `η = 10 ε`; their
/// boxes overlap. Subtracted from the box `[−1, 3] × [−1, 4] × [0.5, 2]`
/// at rest it builds at its closed form, `30 − (2 + η) · h` over the height `h`
/// the box keeps, wherever the diagonals go: kept on the prism's top as
/// it rises through the box's floor (the seamed finish reads the pair,
/// and the gap between their lines decides it apart), discarded as it
/// runs through the box (the kept filter skips them), or kept whole as
/// a cavity (the containment fallback reads every edge).
#[test]
fn a_tool_with_near_parallel_edges_standing_apart_builds() {
    use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
    let tol = t();
    let eta = 10.0 * tol.eps();
    let profile = [(0.0, 0.0), (2.0, 2.0), (2.0, 3.0), (0.0, 1.0 + eta)];
    let a = posed_box(
        "the box",
        [(-1.0, 3.0), (-1.0, 4.0), (0.5, 2.0)],
        &Pose::rest(),
        tol,
    );
    for (what, span, h) in [
        ("rising through the floor", (0.0, 1.0), 0.5),
        ("through the box", (0.0, 3.0), 1.5),
        ("inside the box", (1.0, 1.5), 0.5),
    ] {
        let mut b = Body::<f64>::new();
        prism_ops(
            &mut b,
            &profile,
            span,
            Point3::new,
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut b, tol);
        let tool = finished(what, b, tol);
        let BooleanResult::Body(r) = subtract(&a, &tool, tol).unwrap_or_else(|e| {
            panic!(
                "{what}: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        }) else {
            panic!("{what}: empty");
        };
        let v = topo::test_support::pinned_volume("the measured body", &r.body, tol).volume;
        let closed = 30.0 - (2.0 + eta) * h;
        assert!(
            (v - closed).abs() < 1e-9,
            "{what}: volume {v}, closed form {closed}"
        );
    }
}

/// **Two bricks of the tool a few ε apart on one line escalate, naming
/// only the move that builds.** The tool holds the bricks
/// `[0, 1] × [0, 1] × [0.5, 1.5]` and `[−1, −g] × [−1, 0] × [0.5, 1.5]`,
/// whose edges at the gap lie within `g = 4 ε` of one line inside the
/// box `[−0.5, 0.5]² × [0, 2]`. Whether the result's two edges there
/// share it is in band: the result gate refuses `LineEdges`, whose
/// lever is the edges clearly apart, not clearly on one line (whose
/// reversed wedges overlap, and refuse). Moved
/// clearly apart, `g = 0.25`, it builds: the box's 2 less the two
/// bricks inside it, `0.25 + 0.5 · (0.5 − g)`. A box holding both
/// bricks whole reads the gap on the cavity it reverts, as `LineEdges`.
#[test]
fn bricks_a_hair_apart_on_one_line_escalate_with_the_move_that_builds() {
    let tol = t();
    let tool = |g: f64| {
        posed_boxes(
            "the bricks",
            &[
                [(0.0, 1.0), (0.0, 1.0), (0.5, 1.5)],
                [(-1.0, -g), (-1.0, 0.0), (0.5, 1.5)],
            ],
            &Pose::rest(),
            tol,
        )
    };
    let a = posed_box(
        "the box",
        [(-0.5, 0.5), (-0.5, 0.5), (0.0, 2.0)],
        &Pose::rest(),
        tol,
    );
    let refusal = subtract(&a, &tool(4.0 * tol.eps()), tol).err();
    let Some(
        refusal @ BooleanError::Escalated {
            decision: topo::BooleanDecision::LineEdges,
            diag,
        },
    ) = refusal
    else {
        panic!("{refusal:?}, not the line's escalation");
    };
    assert_eq!(
        refusal.render(geom_brep::recourse::Reading::Build),
        format!(
            "whether two straight edges lie on one line along a length is undecided: margin {:e} \
             lies inside the ambiguity band ({:e}, {:e}). Recourse: move the geometry so the \
             straight edges along that line clearly stand apart",
            diag.margin,
            diag.band.zero(),
            diag.band.escalate()
        )
    );
    let g = 0.25;
    let BooleanResult::Body(r) = subtract(&a, &tool(g), tol).unwrap_or_else(|e| {
        panic!(
            "moved apart: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    }) else {
        panic!("moved apart: empty");
    };
    let v = topo::test_support::pinned_volume("the measured body", &r.body, tol).volume;
    let closed = 2.0 - 0.25 - 0.5 * (0.5 - g);
    assert!(
        (v - closed).abs() < 1e-9,
        "moved apart: volume {v}, closed form {closed}"
    );
    // A box holding both bricks whole takes the containment fallback,
    // which reads the cavity's own lines before reverting it: the same
    // gap escalates there as `LineEdges`.
    let around = posed_box(
        "the box round them",
        [(-2.0, 2.0), (-2.0, 2.0), (0.0, 2.0)],
        &Pose::rest(),
        tol,
    );
    let refusal = subtract(&around, &tool(4.0 * tol.eps()), tol).err();
    assert!(
        matches!(
            refusal,
            Some(BooleanError::Escalated {
                decision: topo::BooleanDecision::LineEdges,
                ..
            })
        ),
        "the box round them: {refusal:?}, not the cavity line's escalation"
    );
}

/// **A minted edge's in-band gap is the operands' own.** The bricks of
/// [`bricks_a_hair_apart_on_one_line_escalate_with_the_move_that_builds`]
/// reaching past the box's top, `z ∈ [0.5, 2.5]`, so each edge at the gap
/// would end on a vertex the op mints where it crosses the top. The gap
/// is read in band before the result gate, where the bricks' faces cross
/// the top (the contact reading of the containment), and its margin is
/// the bricks' gap `g = 4 ε` up to rounding: the reading is of the
/// operands' geometry, which moving reaches, not of the kernel's
/// arithmetic.
#[test]
fn a_minted_edges_in_band_gap_is_the_operands_own() {
    let tol = t();
    let g = 4.0 * tol.eps();
    let tool = posed_boxes(
        "the tall bricks",
        &[
            [(0.0, 1.0), (0.0, 1.0), (0.5, 2.5)],
            [(-1.0, -g), (-1.0, 0.0), (0.5, 2.5)],
        ],
        &Pose::rest(),
        tol,
    );
    let a = posed_box(
        "the box",
        [(-0.5, 0.5), (-0.5, 0.5), (0.0, 2.0)],
        &Pose::rest(),
        tol,
    );
    let refusal = subtract(&a, &tool, tol).err();
    let Some(BooleanError::Escalated {
        decision: topo::BooleanDecision::Containment { .. },
        diag,
    }) = refusal
    else {
        panic!("{refusal:?}, not the containment's escalation");
    };
    let margin: f64 = format!("{:e}", diag.margin).parse().unwrap();
    assert!(
        (margin.abs() - g).abs() < 1e-3 * g,
        "the margin {margin:e} is the bricks' gap {g:e}"
    );
}

/// Tier 3 passes `body`, and tier 3′ refuses it over `records` once,
/// with `CoincidentWedgesOverlap` naming two edges on the line through
/// `a` and `b` at `pose`.
fn wedges_refuse(
    what: &str,
    body: &Body<f64>,
    records: &ContactRecords,
    pose: &Pose,
    [a, b]: [[f64; 3]; 2],
) {
    assert_eq!(validate_geometric(body, t()), Ok(()), "{what}: tier 3");
    let errors = validate_pseudomanifold(body, records, t())
        .expect_err(&format!("{what}: tier 3′ refuses the line's wedges"));
    let [
        ValidationError::CoincidentWedgesOverlap {
            edges: [ea, eb],
            witness,
        },
    ] = &errors[..]
    else {
        panic!("{what}: only the line's wedges refuse, got {errors:?}");
    };
    on_the_line(what, body, [*ea, *eb], pose, [a, b], witness);
}

/// The finish gate refuses `body` handed `records`, with
/// `CoincidentWedgesOverlap` alone, naming two edges on the line through
/// `a` and `b` at `pose`.
fn gate_refuses(
    what: &str,
    body: &Body<f64>,
    records: ContactRecords,
    pose: &Pose,
    [a, b]: [[f64; 3]; 2],
) {
    let refusal = topo::finish(topo::Built::of(body.clone()).recording(records), t())
        .map(|done| done.bar())
        .expect_err(&format!("{what}: the gate refuses the line's wedges"));
    let [
        ValidationError::CoincidentWedgesOverlap {
            edges: [ea, eb],
            witness,
        },
    ] = refusal.as_slice()
    else {
        panic!("{what}: only the line's wedges refuse at the gate, got {refusal:?}");
    };
    on_the_line(what, body, [*ea, *eb], pose, [a, b], witness);
}

/// `ea` and `eb` are two edges ending on the line through `a` and `b`
/// at `pose`.
fn on_the_line(
    what: &str,
    body: &Body<f64>,
    [ea, eb]: [topo::EdgeKey; 2],
    pose: &Pose,
    [a, b]: [[f64; 3]; 2],
    witness: &impl std::fmt::Display,
) {
    assert_ne!(ea, eb, "{what}: two edges");
    let (p, q) = (pose.at(a), pose.at(b));
    let axis = (q - p).normalize();
    for edge in [ea, eb] {
        let (v0, v1) = body.edge_vertices(edge).unwrap();
        for v in [v0, v1] {
            let x = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let off = (x - p).cross(axis).norm();
            assert!(
                off < 1e-9,
                "{what}: {edge:?} ends at {:?}, off the line by {off:e} (read at {witness})",
                at(x)
            );
        }
    }
}

/// **Two wedges on one line a hair apart refuse undecided, named.** The
/// brick over quadrant 1 and a prism beside it along the z-axis, each
/// its own solid with the touch recorded, both `h = 0.1` tall. The
/// prism's wall leans `δ = 40 ε` off the brick's `x = 0` face across
/// its unit width, so every point of the two lies decided apart or
/// decided on, but the sheets' angle `δ` read at the edge's length `h`
/// is `4 ε`, in band. The two findings are exactly the wedges' own
/// `CoincidentWedgesOverlapUndecided { why: InBand }` and arm 2's
/// reading of it for the two solids, an undecided touch. The finish
/// gate, handed the same records, refuses the wedges' undecided finding
/// alone: red if its confirm passes a recorded overlap whose sides it
/// could not read.
#[test]
fn two_wedges_a_hair_apart_on_one_line_refuse_undecided() {
    use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
    let tol = t();
    let (d, h) = (40.0 * tol.eps(), 0.1);
    let mut body = posed_box(
        "the brick",
        [(0.0, 1.0), (0.0, 1.0), (0.5, 0.5 + h)],
        &Pose::rest(),
        tol,
    )
    .into_body();
    let mut b = Body::<f64>::new();
    prism_ops(
        &mut b,
        &[(0.0, 0.0), (-d, 1.0), (-1.0, 1.0), (-1.0, 0.0)],
        (0.5, 0.5 + h),
        Point3::new,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut b, tol);
    let prism = finished("the leaning prism", b, tol);
    topo::graft_disjoint(&mut body, &prism).unwrap();
    let unrecorded = validate_pseudomanifold(&body, &ContactRecords::default(), tol)
        .expect_err("the touch is unrecorded");
    let records = topo::test_support::records(
        &body,
        unrecorded.iter().filter_map(|e| match e {
            ValidationError::UnrecordedContact {
                contact: CensusContact::VertexVertex { a, b },
                ..
            } => Some((Cell::Vertex(*a), Cell::Vertex(*b))),
            ValidationError::UnrecordedContact {
                contact: CensusContact::EdgeEdgeOverlap { a, b },
                ..
            } => Some((Cell::Edge(*a), Cell::Edge(*b))),
            _ => None,
        }),
    );
    let errors = validate_pseudomanifold(&body, &records, tol)
        .expect_err("tier 3′ refuses the wedges a hair apart");
    let [
        ValidationError::CoincidentWedgesOverlapUndecided {
            edges: [ea, eb],
            unread: None,
            why: topo::TouchUnread::InBand,
            ..
        },
        ValidationError::CensusUndecidable { what, .. },
    ] = &errors[..]
    else {
        panic!("only the wedges refuse, in band, then arm 2: {unrecorded:?} then {errors:?}");
    };
    assert_ne!(ea, eb, "two edges");
    assert!(
        what.starts_with("they touch, and whether they overlap there is undecided"),
        "arm 2 reads the wedges' in-band reading as an undecided touch: {what}"
    );
    let edges = [*ea, *eb];
    let refusal = topo::finish(topo::Built::of(body).recording(records), tol)
        .map(|done| done.bar())
        .expect_err("the gate refuses the wedges a hair apart");
    assert!(
        matches!(
            refusal.as_slice(),
            [ValidationError::CoincidentWedgesOverlapUndecided {
                edges: at,
                unread: None,
                why: topo::TouchUnread::InBand,
                ..
            }] if *at == edges
        ),
        "the gate's confirm reads the recorded pair's wedges in band, unread: {refusal:?}"
    );
}

/// The slit body reverted without re-pairing, at `pose`, and the
/// slit's record carried onto it: the void door's revert and graft with
/// its refusal taken off put the slit body in a box as a cavity, each
/// face's side reversed. The keel's two edges each bound `2π` less its
/// own 73.3° wedge, so the two 286.7° wedges overlap. The record is the
/// slit's keel record, re-keyed to the graft's keel with its citations.
fn slit_reverted(what: &str, pose: &Pose) -> (Body<f64>, ContactRecords) {
    let host = posed_box(what, [(-1.0, 5.0), (-2.0, 4.0), (-1.0, 3.0)], pose, t()).into_body();
    let (solid, _) = host.solids().next().unwrap();
    let slit = slit_body(pose);
    let cites = the_keels_record(what, &slit, pose);
    let body = topo::test_support::grafted_reverted_unrefused(&host, solid, &slit);
    let [a, b] = keel(what, &body, pose);
    let record = Contact::new(&body, Cell::Edge(a), Cell::Edge(b))
        .unwrap_or_else(|e| panic!("{what}: the grafted keel is not a record: {e:?}"));
    let records = [Cited::new(record, cites)].into_iter().collect();
    (body, records)
}

/// The pinch of unequal bricks, heights 1.5 and 1.25, grafted as a
/// cavity at `pose`: `insert_voids` refuses two edges on one line only
/// where they share both point keys, and the touch is a partial
/// overlap, so the door grafts it as two 270° edges whose wedges overlap
/// by 180°.
fn pinch_cavity(what: &str, pose: &Pose) -> Body<f64> {
    let q1 = posed_box(what, [(0.0, 1.0), (0.0, 1.0), (0.5, 1.5)], pose, t());
    let q3 = posed_box(what, [(-1.0, 0.0), (-1.0, 0.0), (0.5, 1.25)], pose, t());
    let BooleanResult::Body(pinch) = topo::union(&q1, &q3, t()).unwrap() else {
        panic!("{what}: the pinch is empty");
    };
    let cavity = pinch.body.into_body();
    let mut dst = posed_box(what, [(-2.0, 2.0), (-2.0, 2.0), (0.0, 2.0)], pose, t()).into_body();
    let (solid, _) = dst.solids().next().unwrap();
    let evidence = VoidEvidence {
        shells: cavity
            .shells()
            .map(|(s, _)| (s, VoidContainment::Probed(topo::SolidContainment::In)))
            .collect(),
    };
    let solids = vec![solid; cavity.solids().count()];
    topo::insert_voids(&mut dst, &solids, cavity, &evidence)
        .unwrap_or_else(|e| panic!("{what}: the graft: {e:?}"));
    dst
}

/// The records of every touch tier 3′ finds unrecorded on `body`: each
/// edge–edge overlap, vertex on an edge, and vertex on a vertex. Panics
/// on any other contact found unrecorded.
fn the_touch_recorded(what: &str, body: &Body<f64>) -> ContactRecords {
    let errors = validate_pseudomanifold(body, &ContactRecords::default(), t())
        .expect_err(&format!("{what}: the touch is unrecorded"));
    topo::test_support::records(
        body,
        errors.iter().filter_map(|e| match e {
            ValidationError::UnrecordedContact { contact, .. } => Some(match *contact {
                CensusContact::EdgeEdgeOverlap { a, b } => (Cell::Edge(a), Cell::Edge(b)),
                CensusContact::VertexOnEdge { vertex, edge } => {
                    (Cell::Vertex(vertex), Cell::Edge(edge))
                }
                CensusContact::VertexVertex { a, b } => (Cell::Vertex(a), Cell::Vertex(b)),
                ref other => panic!("{what}: only the touch stands unrecorded, got {other:?}"),
            }),
            _ => None,
        }),
    )
}

/// **The slit body reverted without re-pairing refuses at tier 3′.**
/// [`slit_reverted`]: tier 3 reads each wedge alone and passes it;
/// tier 3′ reads the two on their line over the slit's record and
/// refuses the pair.
#[test]
fn the_slit_body_reverted_unpaired_refuses_its_wedges_at_tier_3_prime() {
    for pose in poses() {
        let what = pose.label;
        let (body, records) = slit_reverted(what, &pose);
        wedges_refuse(what, &body, &records, &pose, [MEET, OPEN]);
    }
}

/// **The slit body reverted, its keel recorded, refuses at the finish
/// gate.** [`slit_reverted`]: the record backs the overlap and never its
/// sides, so the gate's confirmation reads the two wedges and refuses
/// them, where it once finished the body at tier 3′. Red if the gate's
/// edge–edge confirm reads no sides.
#[test]
fn the_slit_body_reverted_and_recorded_refuses_its_wedges_at_the_gate() {
    for pose in poses() {
        let what = pose.label;
        let (body, records) = slit_reverted(what, &pose);
        gate_refuses(what, &body, records, &pose, [MEET, OPEN]);
    }
}

/// **The pinch of unequal bricks grafted as a cavity refuses at tier
/// 3′, with its records.** [`pinch_cavity`]. Recorded (the overlap and
/// the lower brick's top vertex on the taller brick's edge), the touch
/// still refuses, for its wedges.
#[test]
fn the_unequal_pinch_grafted_as_a_cavity_refuses_its_wedges_at_tier_3_prime() {
    for pose in poses() {
        let what = pose.label;
        let dst = pinch_cavity(what, &pose);
        let records = the_touch_recorded(what, &dst);
        assert_eq!(records.len(), 2, "{what}: the overlap and its upper bound");
        wedges_refuse(
            what,
            &dst,
            &records,
            &pose,
            [[0.0, 0.0, 0.5], [0.0, 0.0, 1.5]],
        );
    }
}

/// **The recorded unequal pinch refuses at the finish gate**, as tier
/// 3′ refuses it: [`pinch_cavity`] with its two records handed to
/// `finish`, which once returned it finished at tier 3′ having read no
/// side. Red if the gate's edge–edge confirm reads no sides.
#[test]
fn the_recorded_unequal_pinch_refuses_its_wedges_at_the_gate() {
    for pose in poses() {
        let what = pose.label;
        let dst = pinch_cavity(what, &pose);
        let records = the_touch_recorded(what, &dst);
        gate_refuses(
            what,
            &dst,
            records,
            &pose,
            [[0.0, 0.0, 0.5], [0.0, 0.0, 1.5]],
        );
    }
}

/// **A second solid near a body whose own wedges overlap is not cleared
/// past them.** The pinch grafted as a cavity (above), at rest, with a
/// small brick floating inside the taller cavity as a second solid. The
/// host's own two edges on the z-axis overlap, its boundary crossing
/// itself, so arm 2 reads no placement of the brick against the host's
/// material and refuses the pair on that crossing, beside the host's own
/// finding.
#[test]
fn a_brick_floating_in_a_cavity_whose_wedges_overlap_refuses_on_that_crossing() {
    let pose = Pose::rest();
    let what = "floating";
    let mut dst = pinch_cavity(what, &pose);
    let brick = posed_box(what, [(0.4, 0.6), (0.4, 0.6), (0.9, 1.1)], &pose, t());
    topo::graft_disjoint(&mut dst, &brick).unwrap();
    assert_eq!(validate_geometric(&dst, t()), Ok(()), "tier 3");
    let unrecorded = validate_pseudomanifold(&dst, &ContactRecords::default(), t())
        .expect_err("the touch is unrecorded");
    let records = topo::test_support::records(
        &dst,
        unrecorded.iter().filter_map(|e| match e {
            ValidationError::UnrecordedContact {
                contact: CensusContact::VertexOnEdge { vertex, edge },
                ..
            } => Some((Cell::Vertex(*vertex), Cell::Edge(*edge))),
            ValidationError::UnrecordedContact {
                contact: CensusContact::EdgeEdgeOverlap { a, b },
                ..
            } => Some((Cell::Edge(*a), Cell::Edge(*b))),
            _ => None,
        }),
    );
    let errors =
        validate_pseudomanifold(&dst, &records, t()).expect_err("the host's wedges refuse");
    let [
        ValidationError::CoincidentWedgesOverlap { .. },
        ValidationError::CensusUndecidable { what, .. },
    ] = &errors[..]
    else {
        panic!("the host's wedges, then arm 2 on the pair: {errors:?}");
    };
    assert!(
        what.starts_with("another finding reports one part's boundary crossing itself"),
        "arm 2 refuses the pair on the host's own crossing: {what}"
    );
}

/// The finish gate refuses `body` handed `records` with one
/// `UnrecordedContact { EdgeEdgeOverlap }` alone, naming `pair`.
fn gate_refuses_unrecorded(
    what: &str,
    body: &Body<f64>,
    records: ContactRecords,
    pair: [EdgeKey; 2],
) {
    let refusal = topo::finish(topo::Built::of(body.clone()).recording(records), t())
        .map(|done| done.bar())
        .expect_err(&format!(
            "{what}: the gate refuses the unrecorded coincidence"
        ));
    let [
        ValidationError::UnrecordedContact {
            contact: CensusContact::EdgeEdgeOverlap { a, b },
            ..
        },
    ] = refusal.as_slice()
    else {
        panic!("{what}: only the unrecorded coincidence refuses at the gate, got {refusal:?}");
    };
    let mut named = [*a, *b];
    let mut want = pair;
    named.sort();
    want.sort();
    assert_eq!(named, want, "{what}: the refusal names the coincident pair");
}

/// **The one-end slit's keel, its record withheld, refuses at the gate.**
/// Its two edges leave the meeting point along one line: tier 3 finds a
/// coincidence there, keeps no fact of it, and hands it to the gate,
/// which refuses it unrecorded, as it refuses the same keel reverted
/// ([`slit_reverted`]), whose wedges overlap. Red if tier 3 passes two
/// lines along one ray silently, or the gate reads a coincidence's
/// shared bounds as its record.
#[test]
fn the_slit_keel_handed_no_record_refuses_unrecorded_at_the_gate() {
    for pose in poses() {
        let what = pose.label;
        let slit = slit_body(&pose);
        let pair = keel(what, &slit, &pose);
        gate_refuses_unrecorded(
            &format!("{what}, the slit"),
            &slit,
            ContactRecords::default(),
            pair,
        );
        let (body, _) = slit_reverted(what, &pose);
        let pair = keel(what, &body, &pose);
        gate_refuses_unrecorded(
            &format!("{what}, the slit reverted"),
            &body,
            ContactRecords::default(),
            pair,
        );
        // A record of one keel edge with an edge it does not meet backs
        // nothing: it refuses stale, and the keel still refuses unrecorded.
        let [a, b] = keel(what, &slit, &pose);
        let ends = |e| {
            let (v0, v1) = slit.edge_vertices(e).unwrap();
            [v0, v1]
        };
        let far = slit
            .edges()
            .map(|(k, _)| k)
            .find(|&k| ends(k).iter().all(|v| !ends(a).contains(v)))
            .unwrap();
        let refusal = topo::finish(
            topo::Built::of(Body::clone(&slit)).recording(topo::test_support::records(
                &slit,
                [(Cell::Edge(a), Cell::Edge(far))],
            )),
            t(),
        )
        .map(|done| done.bar())
        .expect_err(&format!("{what}: a record of one keel edge backs the keel"));
        assert!(
            refusal.iter().any(|f| matches!(
                f,
                ValidationError::UnrecordedContact {
                    contact: CensusContact::EdgeEdgeOverlap { a: x, b: y },
                    ..
                } if [*x, *y] == [a.min(b), a.max(b)]
            )),
            "{what}: the keel stands unrecorded beside a record of one of its edges: {refusal:?}"
        );
    }
}

/// The one-end slit reverted, grafted as a cavity into the larger of two
/// bricks a union pinches along a line, at `pose`: the union's records
/// with it, each a right-sided touch of the pinch, and the slit's keel,
/// its wedges overlapping, unrecorded.
fn slit_reverted_in_a_pinch(what: &str, pose: &Pose) -> (Body<f64>, ContactRecords) {
    let q1 = posed_box(what, [(-1.0, 5.0), (-2.0, 4.0), (-1.0, 3.0)], pose, t());
    let q3 = posed_box(what, [(-3.0, -1.0), (-4.0, -2.0), (-1.0, 2.5)], pose, t());
    let BooleanResult::Body(pinch) = topo::union(&q1, &q3, t()).unwrap() else {
        panic!("{what}: the pinch is empty");
    };
    let records = pinch.body.records().clone();
    assert_eq!(
        topo::finish(
            topo::Built::of(Body::clone(&pinch.body)).recording(records.clone()),
            t()
        )
        .map(|done| done.bar()),
        Ok(topo::Bar::Tier3Prime),
        "{what}: the pinch finishes at tier 3′ on its records"
    );
    let host = pinch.body.into_body();
    let corner = pose.at([5.0, 4.0, 3.0]);
    let solid = host
        .vertices()
        .find(|(_, v)| host.get_point(v.point).unwrap().distance(corner) < 1e-9)
        .and_then(|(v, _)| host.faces_of_vertex(v))
        .and_then(|faces| host.solid_of_face(faces[0]))
        .unwrap_or_else(|| panic!("{what}: the larger brick"));
    let slit = slit_body(pose);
    let body = topo::test_support::grafted_reverted_unrefused(&host, solid, &slit);
    (body, records)
}

/// **A wrong-side pair beside a confirmed record does not finish at tier
/// 3′.** [`slit_reverted_in_a_pinch`]: the keel's two edges leave the
/// meeting point along one line with overlapping wedges, and the body is
/// handed only the pinch's records, which confirm. Tier 3 hands the keel
/// to the gate, which refuses it `UnrecordedContact`, where the gate
/// once finished the body at tier 3′ having read no side of it. Red if
/// tier 3 stops handing the coincidence on.
#[test]
fn a_wrong_side_pair_beside_a_confirmed_record_refuses_unrecorded_at_the_gate() {
    for pose in poses() {
        let what = pose.label;
        let (body, records) = slit_reverted_in_a_pinch(what, &pose);
        assert!(!records.is_empty(), "{what}: the pinch holds its records");
        let pair = keel(what, &body, &pose);
        gate_refuses_unrecorded(what, &body, records, pair);
    }
}

/// R2 review probes of PR 8844 (not part of the PR).
mod r2_probes {
    use super::*;

    /// Claim 4e: the census, handed no record, names the pair tier 3
    /// hands on; and the tier-3-only door passes the body.
    #[test]
    fn r2_the_census_reads_the_keel_tier_3_hands_on() {
        for pose in poses() {
            let what = pose.label;
            let slit = slit_body(&pose);
            let (reverted, _) = slit_reverted(what, &pose);
            for (name, body) in [("slit", Body::clone(&slit)), ("reverted", reverted)] {
                let mut pair = keel(what, &body, &pose);
                pair.sort();
                assert_eq!(validate_geometric(&body, t()), Ok(()), "{what} {name}: tier 3");
                let found = validate_pseudomanifold(&body, &ContactRecords::default(), t())
                    .expect_err("unrecorded");
                assert!(
                    found.iter().any(|f| matches!(f,
                        ValidationError::UnrecordedContact {
                            contact: CensusContact::EdgeEdgeOverlap { a, b }, ..
                        } if [(*a).min(*b), (*a).max(*b)] == pair)),
                    "{what} {name}: census does not name the keel: {found:?}"
                );
            }
        }
    }

    /// Claim 5: the untied, unrecorded coincidence beside a confirmed
    /// record. Prints what the gate says.
    #[test]
    fn r2_the_untied_pinch_beside_a_confirmed_record() {
        let pose = Pose::rest();
        let what = "r2 untied";
        let dst = pinch_cavity(what, &pose);
        let all = the_touch_recorded(what, &dst);
        let errors = validate_pseudomanifold(&dst, &ContactRecords::default(), t()).unwrap_err();
        let only_vertex = topo::test_support::records(
            &dst,
            errors.iter().filter_map(|e| match e {
                ValidationError::UnrecordedContact {
                    contact: CensusContact::VertexOnEdge { vertex, edge },
                    ..
                } => Some((Cell::Vertex(*vertex), Cell::Edge(*edge))),
                _ => None,
            }),
        );
        assert_eq!(only_vertex.len(), 1);
        let bar = |r: ContactRecords| {
            topo::finish(topo::Built::of(dst.clone()).recording(r), t()).map(|d| d.bar())
        };
        println!("[r2] untied pinch, vertex record only: {:?}", bar(only_vertex));
        println!("[r2] untied pinch, no record: {:?}", bar(ContactRecords::default()));
        println!("[r2] untied pinch, both records: {:?}", bar(all));
    }

    /// Claims 3 and 7 (M10): a spike whose two straight sides leave its
    /// tip at angle `w` over arms 1 and 2. Prints what the gate says.
    #[test]
    fn r2_an_in_band_angle_straight_pair() {
        use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
        let tol = t();
        let eps = tol.eps();
        for k in [0.0, 0.3, 0.9, 2.0, 4.0, 8.0, 20.0, 100.0, 1.0e4] {
            let w = k * eps;
            let profile = [
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, -1.0),
                (3.0, -1.0),
                (3.0, 1.0),
                (2.0, 1.0),
                (2.0, 2.0 * w),
            ];
            let built = std::panic::catch_unwind(|| {
                let mut b = Body::<f64>::new();
                prism_ops(&mut b, &profile, (0.0, 1.0), Point3::new, FaceGeometry::Certified, tol);
                describe_as_intersections(&mut b, tol);
                b
            });
            let Ok(b) = built else {
                println!("[r2] spike w = {k} eps: the fixture's own ops refuse (panic above)");
                continue;
            };
            let tier3 = validate_geometric(&b, tol);
            let census = validate_pseudomanifold(&b, &ContactRecords::default(), tol);
            let gate = topo::finish(topo::Built::of(b), tol).map(|d| d.bar());
            println!("[r2] spike w = {k} eps:\n  tier3 = {tier3:?}\n  census = {census:?}\n  gate = {gate:?}");
        }
    }

    /// Claims 3 and 7 (M10): a corner whose short side, `arm` long,
    /// leaves at `deg` degrees off the long side.
    #[test]
    fn r2_a_short_arm_corner_pair() {
        use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
        let tol = t();
        let eps = tol.eps();
        for (arm, deg) in [(15.0, 30.0), (15.0, 3.0), (15.0, 0.5), (30.0, 15.0), (30.0, 1.0), (100.0, 4.0), (100.0, 0.3), (1000.0, 0.03)] {
            let th = f64::to_radians(deg);
            let a = (arm * eps * th.cos(), arm * eps * th.sin());
            let profile = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0), a];
            let built = std::panic::catch_unwind(|| {
                let mut b = Body::<f64>::new();
                prism_ops(&mut b, &profile, (0.0, 1.0), Point3::new, FaceGeometry::Certified, tol);
                describe_as_intersections(&mut b, tol);
                b
            });
            let Ok(b) = built else {
                println!("[r2] corner arm = {arm} eps, {deg} deg: the fixture's own ops refuse");
                continue;
            };
            let tier3 = validate_geometric(&b, tol).map_err(|e| format!("{e:?}").chars().take(300).collect::<String>());
            let census = validate_pseudomanifold(&b, &ContactRecords::default(), tol).map_err(|e| format!("{e:?}").chars().take(400).collect::<String>());
            let gate = topo::finish(topo::Built::of(b), tol).map(|d| d.bar()).map_err(|e| format!("{e:?}").chars().take(400).collect::<String>());
            println!("[r2] corner arm = {arm} eps, {deg} deg:\n  tier3 = {tier3:?}\n  census = {census:?}\n  gate = {gate:?}");
        }
    }

    /// The row M10 owes (claim 7): a short side leaving a corner at an
    /// angle the band reads neither zero nor apart, its sense decided.
    /// At the head the gate finishes it at tier 3, tier 3 having passed
    /// the pair silently; with the census's line reading dropped (M10)
    /// the pair is handed on and refuses unrecorded. And the mover
    /// outside the PR's table: the same corner with the short side's far
    /// end inside the band's zero of its neighbour built on main and
    /// refuses now.
    #[test]
    fn r2_the_in_band_corner_finishes_and_the_zero_band_corner_refuses() {
        use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
        let tol = t();
        let eps = tol.eps();
        let gate = |arm: f64, deg: f64| {
            let th = f64::to_radians(deg);
            let a = (arm * eps * th.cos(), arm * eps * th.sin());
            let profile = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0), a];
            let mut b = Body::<f64>::new();
            prism_ops(&mut b, &profile, (0.0, 1.0), Point3::new, FaceGeometry::Certified, tol);
            describe_as_intersections(&mut b, tol);
            topo::finish(topo::Built::of(b), tol).map(|d| d.bar())
        };
        for (arm, deg) in [(15.0, 30.0), (30.0, 15.0), (100.0, 4.0)] {
            assert_eq!(gate(arm, deg), Ok(topo::Bar::Tier3), "in band: arm {arm} eps at {deg} deg");
        }
        for (arm, deg) in [(15.0, 3.0), (30.0, 1.0), (100.0, 0.3), (1000.0, 0.03)] {
            let got = gate(arm, deg);
            assert!(
                matches!(&got, Err(f) if !f.as_slice().is_empty() && f.as_slice().iter().all(|f| matches!(f,
                    ValidationError::UnrecordedContact {
                        contact: CensusContact::EdgeEdgeOverlap { .. }, .. }))),
                "zero band: arm {arm} eps at {deg} deg: {got:?}"
            );
        }
    }
}
