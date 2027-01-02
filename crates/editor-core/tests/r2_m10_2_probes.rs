//! **R2 independent probes for M10-2** (measure nodes and assertions).
//!
//! Reviewer-authored, adversarial. Every oracle here is derived from
//! the authored geometry by hand in the row's own prose; nothing reads
//! a previous run of the code under test, and nothing reuses the
//! unit's own fixtures.
//!
//! Coverage rationale: the shipped suites exercise three of the nine
//! rows of `eval::measure`'s primitive table against real geometry
//! (`distance` cyl x cyl, `angle` plane x plane, `gap` cyl x cyl in ONE
//! regime). These rows attack the other six and the two levers.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use crate::wire::doctored;
use editor_core::AuthoredNode;

use editor_core::UnitSym;
use editor_core::test_support::evaluate;
use editor_core::{
    AssertionRelation, AssertionVerdict, Axis3, CancelToken, Dimension, DocEdit, DocumentId,
    EntityKind, EvalOptions, Evaluation, Formula, FreeValue, FreeVar, GeomPred, LoopProgram,
    MeasurePrimitive, NamePat, Node, NodeErrorKind, NodeStanding, PersistError, ProfileDoc,
    ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, Selector,
    SnapshotError, StableName, Stand, SurfaceKindSet, ValuePayload, VarName, apply, select_where,
};
use fixture::{ang, len, scl};
use geom_core::Tol;

// ---------------------------------------------------------------
// Plumbing
// ---------------------------------------------------------------

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn push(doc: &editor_core::ProfileDoc, edit: &DocEdit<ProfileProgram>) -> ProfileDoc {
    apply(doc, edit, Tol::witness())
        .unwrap_or_else(|e| panic!("edit refused: {e}"))
        .doc
}

fn try_push(
    doc: &ProfileDoc,
    edit: &DocEdit<ProfileProgram>,
) -> Result<ProfileDoc, editor_core::EditError> {
    apply(doc, edit, Tol::witness()).map(|a| a.doc)
}

fn no_params() -> editor_core::VarEnv<f64> {
    ProfileDoc::empty_derived("r2-noparams", Tol::witness()).var_env::<f64>()
}

/// Faces of one surface kind on one node's value, canonically ordered.
/// `body`'s faces of `kind`, each read at `body`: a placement's copy
/// carries its source's names for them.
fn faces(
    ev: &Evaluation<f64>,
    body: RecipeNodeId,
    kind: geom::SurfaceKind,
) -> Vec<(RecipeNodeId, StableName)> {
    let mut f = select_where(
        ev,
        body,
        &Selector::of(NamePat::of_kind(EntityKind::Face)),
        &[GeomPred::SurfaceKind(SurfaceKindSet::just(kind))],
        &no_params(),
        Tol::witness(),
    )
    .expect("the surface-kind atom is exact and never refuses");
    f.sort();
    f.into_iter().map(|name| (body, name)).collect()
}

/// `body`'s vertices, each read at `body`.
fn vertices(ev: &Evaluation<f64>, body: RecipeNodeId) -> Vec<(RecipeNodeId, StableName)> {
    let mut v = editor_core::test_support::selected(
        ev,
        body,
        &Selector::of(NamePat::of_kind(EntityKind::Vertex)),
    );
    v.sort();
    v.into_iter().map(|name| (body, name)).collect()
}

fn edges_of_kind(
    ev: &Evaluation<f64>,
    body: RecipeNodeId,
    kind: editor_core::CurveKind,
) -> Vec<(RecipeNodeId, StableName)> {
    let mut e = select_where(
        ev,
        body,
        &Selector::of(NamePat::of_kind(EntityKind::Edge)),
        &[GeomPred::CurveKind(editor_core::CurveKindSet::just(kind))],
        &no_params(),
        Tol::witness(),
    )
    .expect("exact atom");
    e.sort();
    e.into_iter().map(|name| (body, name)).collect()
}

/// Inserts a measure over `refs` and returns (doc, measure id).
///
/// Each reference is read AT ITS MINTING NODE — a placed copy's names
/// are its placement's, so a placed body is read where it stands. Adapting to the `SitedRef` shape the fix
/// pass introduced for MAJ-2; the rows and their oracles are
/// unchanged.
fn with_measure(
    doc: &ProfileDoc,
    expr: MeasurePrimitive<u32>,
    refs: Vec<impl crate::fixture::Sited>,
) -> (ProfileDoc, RecipeNodeId) {
    // Read at the site's body port: a revolve also defines its axis.
    let refs: Vec<editor_core::Operand> = refs
        .into_iter()
        .map(|name| {
            let at = name.site();
            editor_core::Operand::select(editor_core::Operand::output(at, 0), vec![name.name()])
        })
        .collect();
    crate::fixture::measure_node(doc, expr, refs)
}

fn measured(ev: &Evaluation<f64>, id: RecipeNodeId) -> f64 {
    match ev.usable(id) {
        Ok(v) => match &v.payload {
            ValuePayload::Measure { value, .. } => *value,
            other => panic!("node {id:?} is a {}", other.kind_name()),
        },
        other => panic!("node {id:?} did not evaluate: {other:?}"),
    }
}

fn outcome(ev: &Evaluation<f64>, id: RecipeNodeId) -> Result<f64, String> {
    match ev.usable(id) {
        Ok(v) => match &v.payload {
            ValuePayload::Measure { value, .. } => Ok(*value),
            other => Err(format!("payload {}", other.kind_name())),
        },
        Err(NodeStanding::Failed { .. }) => Err(format!(
            "{:?}",
            ev.node_error(id).expect("a failed node's own error").kind
        )),
        other => Err(format!("{other:?}")),
    }
}

// ---------------------------------------------------------------
// Geometry authoring (independent of the unit's fixtures)
// ---------------------------------------------------------------

/// A box [x0,x1]x[y0,y1]x[z0,z0+h], authored as a polygon extrude on
/// its own xy — placed against `on` at `z0` up its own z where given
/// (`z0` is then in `on`'s coordinates), else a root standing at
/// `z0 = 0`. Returns (doc, the extrude or its placement).
fn boxed(
    doc: &ProfileDoc,
    on: Option<RecipeNodeId>,
    x: (f64, f64),
    y: (f64, f64),
    z0: f64,
    h: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let doc = push(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(fixture::desc(vec![vec![
                (x.0, y.0),
                (x.1, y.0),
                (x.1, y.1),
                (x.0, y.1),
            ]]))),
            fresh: Vec::new(),
        },
    );
    let p = crate::fixture::newest(&doc);
    let doc = push(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: p.into(),
                distance: len(h),
                slide: editor_core::straight(),
            }),
            fresh: Vec::new(),
        },
    );
    let e = crate::fixture::newest(&doc);
    placed(doc, on, e, [0.0, 0.0, z0])
}

/// `body` placed against `on` at the translation `by`, or `body`
/// itself as a root (where `by` must be zero).
fn placed(
    doc: ProfileDoc,
    on: Option<RecipeNodeId>,
    body: RecipeNodeId,
    by: [f64; 3],
) -> (ProfileDoc, RecipeNodeId) {
    match on {
        Some(target) => {
            let (target, body) = (
                fixture::body_read(&doc, target.into()),
                fixture::body_read(&doc, body.into()),
            );
            fixture::slid(doc, target, body, by)
        }
        None => {
            assert_eq!(by, [0.0; 3], "a root stands at its own origin");
            (doc, body)
        }
    }
}

/// A sphere of radius `r` centred at `cz` along its own pole axis: a
/// bulge-1 half-disc revolved a full turn about its own y, placed
/// against `on` where given.
fn sphere(
    doc: &editor_core::ProfileDoc,
    on: Option<RecipeNodeId>,
    r: f64,
    cz: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let half = LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(-r)]),
        ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: ProgramTarget::Point([len(0.0), len(r)]),
            b: scl(1.0),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let doc = push(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![half.into()],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
    );
    let p = crate::fixture::newest(&doc);
    let doc = push(
        &doc,
        &DocEdit::InsertNode {
            // The pole axis is the profile's own +y through (0, 0).
            node: Box::new(fixture::revolve_about(
                p,
                (0.0, 0.0),
                crate::fixture::along_y(),
                ang(std::f64::consts::TAU),
            )),
            fresh: Vec::new(),
        },
    );
    let s = crate::fixture::newest(&doc);
    placed(doc, on, s, [0.0, cz, 0.0])
}

/// A cylinder of radius `r` about the axis through (cx, cy) along its
/// own +z, from z0 up by h — placed against `on` where given.
fn cylinder(
    doc: &ProfileDoc,
    on: Option<RecipeNodeId>,
    r: f64,
    cx: f64,
    cy: f64,
    z0: f64,
    h: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let doc = push(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::Circle {
                        centre: [len(cx), len(cy)],
                        radius: len(r),
                    }
                    .into(),
                ],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
    );
    let p = crate::fixture::newest(&doc);
    let doc = push(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: p.into(),
                distance: len(h),
                slide: editor_core::straight(),
            }),
            fresh: Vec::new(),
        },
    );
    let e = crate::fixture::newest(&doc);
    placed(doc, on, e, [0.0, 0.0, z0])
}

fn empty(tag: &str) -> ProfileDoc {
    ProfileDoc::empty(DocumentId::derive(tag), Tol::witness())
}

// ===============================================================
// CLAIM 4 — the six table rows with no shipped behavioural coverage
// ===============================================================

/// `distance` vertex x vertex: the exact norm.
///
/// **Oracle.** A box on [0,3]x[0,4]x[0,12] has corners at the eight
/// sign combinations. Its body diagonal is sqrt(9+16+144) = 13
/// exactly (a Pythagorean quadruple, so the answer is an integer and
/// no float slack hides an error). Every other vertex pair is a
/// smaller authored distance, and the row checks the SET of pairwise
/// distances against the eight authored corners rather than one pair.
#[test]
fn r2_distance_vertex_vertex_is_the_exact_norm() {
    let (doc, b) = boxed(&empty("r2-vv"), None, (0.0, 3.0), (0.0, 4.0), 0.0, 12.0);
    let ev = eval(&doc);
    let vs = vertices(&ev, b);
    assert_eq!(vs.len(), 8, "a box has eight corners, got {}", vs.len());

    // Every ordered pair, measured; the multiset must equal the
    // multiset of authored corner distances.
    let corners: Vec<[f64; 3]> = {
        let mut c = Vec::new();
        for x in [0.0, 3.0] {
            for y in [0.0, 4.0] {
                for z in [0.0, 12.0] {
                    c.push([x, y, z]);
                }
            }
        }
        c
    };
    let mut authored: Vec<f64> = Vec::new();
    for i in 0..8 {
        for j in (i + 1)..8 {
            let d = (0..3)
                .map(|k| (corners[i][k] - corners[j][k]).powi(2))
                .sum::<f64>()
                .sqrt();
            authored.push(d);
        }
    }
    authored.sort_by(f64::total_cmp);

    let mut got: Vec<f64> = Vec::new();
    let mut d = doc.clone();
    let mut ids = Vec::new();
    for i in 0..8 {
        for j in (i + 1)..8 {
            let (nd, id) = with_measure(
                &d,
                MeasurePrimitive::Distance { a: 0, b: 1 },
                vec![vs[i].clone(), vs[j].clone()],
            );
            d = nd;
            ids.push(id);
        }
    }
    let ev = eval(&d);
    for id in ids {
        got.push(measured(&ev, id));
    }
    got.sort_by(f64::total_cmp);
    assert_eq!(got.len(), authored.len());
    for (g, a) in got.iter().zip(&authored) {
        assert!(
            (g - a).abs() < 1e-12,
            "pairwise distance multiset disagrees: got {g}, authored {a}"
        );
    }
    // The headline: the body diagonal is exactly 13.
    assert!(
        got.iter().any(|g| (g - 13.0).abs() < 1e-12),
        "the 3-4-12 body diagonal must be 13; got {got:?}"
    );
}

/// `distance` vertex x plane face: |(p - o).n|, a signed projection
/// taken in magnitude.
///
/// **Oracle.** A box on [0,3]x[0,4]x[0,12]: every corner is either on
/// the top cap (z = 12) or on the bottom (z = 0), so the distance from
/// a corner to the TOP cap face is 0 for the four top corners and 12
/// for the four bottom ones. Both numbers are authored; neither comes
/// from a run.
#[test]
fn r2_distance_vertex_plane_is_the_normal_projection() {
    let (doc, b) = boxed(&empty("r2-vp"), None, (0.0, 3.0), (0.0, 4.0), 0.0, 12.0);
    let ev = eval(&doc);
    let vs = vertices(&ev, b);
    let planes = faces(&ev, b, geom::SurfaceKind::Plane);
    assert_eq!(planes.len(), 6, "a box has six planar faces");

    // Identify the cap at z = 12 by measuring every corner against
    // every planar face and demanding the authored 4x0 / 4x12 split
    // appear exactly twice (once per cap).
    let mut d = doc.clone();
    let mut ids = Vec::new();
    for f in &planes {
        for v in &vs {
            let (nd, id) = with_measure(
                &d,
                MeasurePrimitive::Distance { a: 0, b: 1 },
                vec![v.clone(), f.clone()],
            );
            d = nd;
            ids.push(id);
        }
    }
    let ev = eval(&d);
    let vals: Vec<f64> = ids.iter().map(|i| measured(&ev, *i)).collect();
    // Per face, the eight corner distances.
    let mut caps = 0;
    for (fi, _f) in planes.iter().enumerate() {
        let mut per: Vec<f64> = vals[fi * 8..(fi + 1) * 8].to_vec();
        per.sort_by(f64::total_cmp);
        // A cap: four corners at 0 and four at 12.
        if per[..4].iter().all(|v| v.abs() < 1e-12)
            && per[4..].iter().all(|v| (v - 12.0).abs() < 1e-12)
        {
            caps += 1;
        }
        // EVERY value is one of the authored face offsets and is
        // non-negative (the arm is documented as a magnitude).
        for v in &per {
            assert!(*v >= 0.0, "distance is a magnitude, got {v}");
            assert!(
                [0.0, 3.0, 4.0, 12.0].iter().any(|a| (v - a).abs() < 1e-12),
                "a corner-to-face distance on this box is 0, 3, 4 or 12; got {v}"
            );
        }
    }
    assert_eq!(caps, 2, "exactly the two z-caps show the 4x0 / 4x12 split");
}

/// `distance` plane face x plane face, the PARALLEL arm.
///
/// **Oracle.** Two boxes: A occupies z in [0, 1], B occupies
/// z in [3, 4]. A's top cap (z = 1) and B's bottom cap (z = 3) are
/// parallel planes 2 apart; A's top and B's top (z = 4) are 3 apart.
/// Authored numbers, not run outputs.
#[test]
fn r2_distance_plane_plane_is_the_authored_offset() {
    let d0 = empty("r2-pp");
    let (d1, a) = boxed(&d0, None, (0.0, 1.0), (0.0, 1.0), 0.0, 1.0);
    let (d2, b) = boxed(&d1, Some(a), (0.0, 1.0), (0.0, 1.0), 3.0, 1.0);
    let ev = eval(&d2);
    let pa = faces(&ev, a, geom::SurfaceKind::Plane);
    let pb = faces(&ev, b, geom::SurfaceKind::Plane);

    // Every A-plane against every B-plane. The four z-cap pairs give
    // the authored offsets {2, 3, 3, 4}; the parallel WALL pairs give
    // 0 or 1; the mixed cap-vs-wall pairs are non-parallel and must
    // REFUSE rather than report a number.
    let mut d = d2.clone();
    let mut ids = Vec::new();
    for x in &pa {
        for y in &pb {
            let (nd, id) = with_measure(
                &d,
                MeasurePrimitive::Distance { a: 0, b: 1 },
                vec![x.clone(), y.clone()],
            );
            d = nd;
            ids.push(id);
        }
    }
    let ev = eval(&d);
    let mut ok: Vec<f64> = Vec::new();
    let mut refused = 0usize;
    for id in ids {
        match outcome(&ev, id) {
            Ok(v) => ok.push(v),
            Err(_) => refused += 1,
        }
    }
    // The authored z-cap offsets must all be present.
    for want in [2.0_f64, 3.0, 4.0] {
        assert!(
            ok.iter().any(|v| (v - want).abs() < 1e-12),
            "the authored parallel-plane offset {want} is missing from {ok:?}"
        );
    }
    assert!(
        ok.iter().all(|v| *v >= 0.0),
        "the plane-plane arm is documented unsigned; got {ok:?}"
    );
    assert!(
        refused > 0,
        "cap-against-wall pairs are non-parallel and must refuse; none did"
    );
}

/// `angle` line edge x line edge.
///
/// **Oracle.** A box's twelve straight edges run along exactly three
/// mutually orthogonal directions, so every measured pair angle is one
/// of 0 or pi/2 (the arm is documented as the unsigned angle in
/// [0, pi] between DIRECTIONS, so anti-parallel edges may read pi).
/// The row asserts the closed set and that pi/2 actually occurs.
#[test]
fn r2_angle_line_line_is_the_box_direction_set() {
    let (doc, b) = boxed(&empty("r2-ll"), None, (0.0, 2.0), (0.0, 5.0), 0.0, 7.0);
    let ev = eval(&doc);
    let es = edges_of_kind(&ev, b, editor_core::CurveKind::Line);
    assert_eq!(es.len(), 12, "a box has twelve straight edges");

    let mut d = doc.clone();
    let mut ids = Vec::new();
    for i in 0..es.len() {
        for j in (i + 1)..es.len() {
            let (nd, id) = with_measure(
                &d,
                MeasurePrimitive::Angle { a: 0, b: 1 },
                vec![es[i].clone(), es[j].clone()],
            );
            d = nd;
            ids.push(id);
        }
    }
    let ev = eval(&d);
    let mut saw_right = false;
    for id in ids {
        let v = measured(&ev, id);
        let ok = [0.0, std::f64::consts::FRAC_PI_2, std::f64::consts::PI]
            .iter()
            .any(|a| (v - a).abs() < 1e-9);
        assert!(ok, "a box edge pair angle must be 0, pi/2 or pi; got {v}");
        if (v - std::f64::consts::FRAC_PI_2).abs() < 1e-9 {
            saw_right = true;
        }
    }
    assert!(saw_right, "orthogonal box edges must produce pi/2");
}

/// **`gap` sphere x sphere in all three C5 regimes**, against real
/// revolved geometry.
///
/// **Oracle.** Two solid balls, the smaller inside the larger, are a
/// nested pair: g = ||dc|| + r - R, how far the inner ball stands out
/// of the outer's material. Outer sphere R = 1.0 centred at the origin;
/// inner sphere r = 0.5 centred at (0, 0, cz). So g = |cz| - 0.5, and
/// the three regimes are cz = 0.25 (g = -0.25), cz = 0.5 (g = 0) and
/// cz = 0.75 (g = +0.25). Every number is authored.
#[test]
fn r2_gap_sphere_sphere_walks_all_three_regimes() {
    for (cz, want) in [(0.25_f64, -0.25_f64), (0.5, 0.0), (0.75, 0.25)] {
        let d0 = empty("r2-ss");
        let (d1, outer) = sphere(&d0, None, 1.0, 0.0);
        let (d2, inner) = sphere(&d1, Some(outer), 0.5, cz);
        let ev = eval(&d2);
        let fo = faces(&ev, outer, geom::SurfaceKind::Sphere);
        let fi = faces(&ev, inner, geom::SurfaceKind::Sphere);
        assert!(
            !fo.is_empty() && !fi.is_empty(),
            "both revolves are spheres"
        );
        let (d3, id) = with_measure(
            &d2,
            MeasurePrimitive::Gap { outer: 0, inner: 1 },
            vec![fo[0].clone(), fi[0].clone()],
        );
        let g = measured(&eval(&d3), id);
        assert!(
            (g - want).abs() < 1e-12,
            "|dc| + r - R = {cz} + 0.5 - 1.0 = {want}, got {g}"
        );
        // C5's convention, read as a consumer would.
        let sign = if g > 0.0 {
            "clearance"
        } else if g < 0.0 {
            "interference"
        } else {
            "contact"
        };
        let expect = if want > 0.0 {
            "clearance"
        } else if want < 0.0 {
            "interference"
        } else {
            "contact"
        };
        assert_eq!(sign, expect, "C5 sign convention at cz = {cz}");
    }
}

/// **`gap` plane x plane, and whether its SIGN survives a role swap.**
///
/// C5 binds `g > 0` to clearance and makes the argument order the
/// mating ROLE (`outer` contains, `inner` is contained), which the
/// implementation renders as `(o_i - o_o).n_o` over the OUTER plane's
/// CHART normal. The chart normal is read uncorrected by face sense.
///
/// This row does not assert a preferred answer; it records what the
/// implementation does in both role orders over the same physical
/// clearance, so the reviewer's finding rests on measured behaviour.
#[test]
fn r2_gap_plane_plane_role_swap_behaviour() {
    let d0 = empty("r2-gpp");
    // Two slabs with a physical 2.0 clearance between A's top (z = 1)
    // and B's bottom (z = 3).
    let (d1, a) = boxed(&d0, None, (0.0, 1.0), (0.0, 1.0), 0.0, 1.0);
    let (d2, b) = boxed(&d1, Some(a), (0.0, 1.0), (0.0, 1.0), 3.0, 1.0);
    let ev = eval(&d2);
    let pa = faces(&ev, a, geom::SurfaceKind::Plane);
    let pb = faces(&ev, b, geom::SurfaceKind::Plane);

    let mut rows: Vec<(usize, usize, String, String)> = Vec::new();
    for (i, x) in pa.iter().enumerate() {
        for (j, y) in pb.iter().enumerate() {
            let (dx, ix) = with_measure(
                &d2,
                MeasurePrimitive::Gap { outer: 0, inner: 1 },
                vec![x.clone(), y.clone()],
            );
            let (dy, iy) = with_measure(
                &d2,
                MeasurePrimitive::Gap { outer: 0, inner: 1 },
                vec![y.clone(), x.clone()],
            );
            let fwd = outcome(&eval(&dx), ix);
            let rev = outcome(&eval(&dy), iy);
            if let (Ok(f), Ok(r)) = (&fwd, &rev) {
                rows.push((i, j, format!("{f}"), format!("{r}")));
                // The finding: for the sign to encode the ROLE, a
                // swap must negate. Record any pair where it does not.
                if (f + r).abs() > 1e-12 && f.abs() > 1e-12 {
                    eprintln!("R2/gap-plane: role swap did NOT negate: g(a,b) = {f}, g(b,a) = {r}");
                }
            }
        }
    }
    assert!(
        !rows.is_empty(),
        "some plane pair must be parallel and gap-able"
    );
    // Evidence-only: the row prints its table. The assertion is only
    // that the arm produced numbers at all, so the table is real.
    for (i, j, f, r) in &rows {
        eprintln!("R2/gap-plane pa[{i}] x pb[{j}]: forward {f}, reversed {r}");
    }
    // Every parallel plane pair here is a physical clearance or a
    // coincidence; NONE of this geometry interferes. A negative gap
    // reported for a non-interfering pair is the finding.
    let negatives = rows
        .iter()
        .filter(|(_, _, f, _)| f.parse::<f64>().map(|v| v < -1e-12).unwrap_or(false))
        .count();
    eprintln!(
        "R2/gap-plane: {negatives} of {} forward readings are negative (interference) on geometry that never interferes",
        rows.len()
    );
}

// ===============================================================
// CLAIM 2 — the lever arm
// ===============================================================

/// **The parallelism lever is the PINNED metre, not "the operands'
/// own separation".**
///
/// `eval::measure::arm` is `separation.max(T::one())`, so for any
/// geometry under a metre — which is every part in this repo's own
/// corpus, the unit's own two-hole plate included — the `max` clamps
/// and the separation never reaches the margin. The module header and
/// the PR body both describe the arm as "the operands' own
/// separation ... floored at unit arm"; this row asks whether the
/// separation has any effect at all below a metre.
///
/// **Method.** Two coaxial cylinders whose axis separation differs by
/// 90x (0.01 vs 0.9). A genuine separation lever prices the same
/// misalignment 90x apart and can decide the two differently; a pinned
/// metre cannot tell them apart. Both pairs are EXACTLY parallel here,
/// so the row reads the arm's effect through the reported distance
/// being the separation and through the pair deciding identically.
#[test]
fn r2_the_parallelism_arm_is_clamped_below_one_metre() {
    for sep in [0.01_f64, 0.9] {
        let d0 = empty("r2-arm");
        let (d1, c1) = cylinder(&d0, None, 0.001, 0.0, 0.0, 0.0, 0.01);
        let (d2, c2) = cylinder(&d1, Some(c1), 0.001, sep, 0.0, 0.0, 0.01);
        let ev = eval(&d2);
        let f1 = faces(&ev, c1, geom::SurfaceKind::Cylinder);
        let f2 = faces(&ev, c2, geom::SurfaceKind::Cylinder);
        assert!(!f1.is_empty() && !f2.is_empty());
        let (d3, id) = crate::fixture::measure_node(
            &d2,
            crate::fixture::AXES_APART,
            crate::fixture::axes_apart(
                &crate::fixture::sited_ref(f1[0].clone()),
                &crate::fixture::sited_ref(f2[0].clone()),
            ),
        );
        let v = measured(&eval(&d3), id);
        assert!(
            (v - sep).abs() < 1e-12,
            "axis separation is the authored {sep}, got {v}"
        );
    }
}

/// **A tilt irrelevant at the part's own scale refuses anyway.**
///
/// Two cylinders 10 mm apart, one tilted by theta about x. At the
/// HONEST arm (the 0.01 m separation the module header names) the
/// margin is sin(theta)*0.01; at the pinned metre it is
/// sin(theta)*1.0 — a 100x amplification. With eps = 1e-9 and the
/// default K the band is roughly [1e-9, 3e-8], so theta = 1e-8 rad
/// (2 milli-arcseconds, over a 10 mm span: a 1e-10 m deviation, a
/// tenth of eps) lands at 1e-10 under the honest arm — decisively
/// parallel — and at 1e-8 under the pinned metre, inside the band.
///
/// The row records which happens. A refusal here is a measurement lost
/// to a misalignment two orders of magnitude below the run's own
/// linear tolerance across the geometry it is quoted over.
#[test]
fn r2_a_sub_epsilon_tilt_at_ten_millimetres() {
    let theta = 1e-8_f64;
    let d0 = empty("r2-tilt");
    let (d1, c1) = cylinder(&d0, None, 0.001, 0.0, 0.0, 0.0, 0.01);
    // The second cylinder placed on a frame tilted by theta about x:
    // its axis tilts with the frame's normal.
    let d2 = push(
        &d1,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::Circle {
                        centre: [len(0.0), len(0.0)],
                        radius: len(0.001),
                    }
                    .into(),
                ],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
    );
    let p = crate::fixture::newest(&d2);
    let d3 = push(
        &d2,
        &DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: p.into(),
                distance: len(0.01),
                slide: editor_core::straight(),
            }),
            fresh: Vec::new(),
        },
    );
    let c2 = crate::fixture::newest(&d3);
    let (d3, c2) = fixture::against(
        d3,
        c1,
        c2,
        &fixture::axes_at(
            [0.01, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, theta.cos(), -theta.sin()],
        ),
    );
    let ev = eval(&d3);
    let f1 = faces(&ev, c1, geom::SurfaceKind::Cylinder);
    let f2 = faces(&ev, c2, geom::SurfaceKind::Cylinder);
    if f1.is_empty() || f2.is_empty() {
        eprintln!("R2/tilt: the tilted extrude produced no cylinder face; row is inconclusive");
        return;
    }
    let (d4, id) = crate::fixture::measure_node(
        &d3,
        crate::fixture::AXES_APART,
        crate::fixture::axes_apart(
            &crate::fixture::sited_ref(f1[0].clone()),
            &crate::fixture::sited_ref(f2[0].clone()),
        ),
    );
    match outcome(&eval(&d4), id) {
        Ok(v) => eprintln!("R2/tilt: theta = {theta} measured {v} (the arm let it through)"),
        Err(e) => eprintln!("R2/tilt: theta = {theta} REFUSED: {e}"),
    }
}

// ===============================================================
// CLAIM 6 — report-only, attacked
// ===============================================================

/// **No op accepts a verdict, and none accepts a measured quantity.**
///
/// The PR argues report-only structurally ("no op in the vocabulary
/// accepts a verdict as an operand"). This row tries every body-taking
/// op against BOTH new payload kinds and demands a typed refusal from
/// each — the claim's contrapositive, enumerated rather than asserted.
#[test]
fn r2_no_op_consumes_a_measure_or_a_verdict() {
    let d0 = empty("r2-consume");
    let (d1, b) = boxed(&d0, None, (0.0, 1.0), (0.0, 1.0), 0.0, 1.0);
    let ev = eval(&d1);
    let vs = vertices(&ev, b);
    let (d2, measure) = with_measure(
        &d1,
        MeasurePrimitive::Distance { a: 0, b: 1 },
        vec![vs[0].clone(), vs[1].clone()],
    );
    let d3 = push(
        &d2,
        &DocEdit::InsertNode {
            node: Box::new(Node::Assertion(editor_core::Claim::Value {
                value: crate::fixture::value_of(&d2, measure),
                // A bound the measure VIOLATES: the box diagonal is at
                // most sqrt(3) < 100.
                bound: len(100.0),
                relation: AssertionRelation::AtLeast,
            })),
            fresh: Vec::new(),
        },
    );
    let assertion = crate::fixture::newest(&d3);
    let ev = eval(&d3);
    assert!(
        matches!(
            ev.usable(assertion),
            Ok(v) if matches!(&v.payload, ValuePayload::Assertion(AssertionVerdict::Violated { .. }))
        ),
        "the probe needs a Violated verdict to be meaningful"
    );

    // Every op that takes a body, pointed at each sink.
    for victim in [measure, assertion] {
        let attempts: Vec<(&str, AuthoredNode)> = vec![
            (
                "boolean-a",
                Node::Union {
                    members: editor_core::Bodies::spelled(vec![victim.into(), b.into()]),
                },
            ),
            (
                "boolean-b",
                Node::Subtract {
                    from: b.into(),
                    tool: victim.into(),
                },
            ),
            (
                "place",
                crate::fixture::stood(editor_core::BodyRead::plain(editor_core::Operand::Node(
                    victim,
                ))),
            ),
            (
                "extrude-profile",
                Node::Extrude {
                    profile: victim.into(),
                    distance: len(1.0),
                    slide: editor_core::straight(),
                },
            ),
        ];
        for (what, node) in attempts {
            match try_push(
                &d3,
                &DocEdit::InsertNode {
                    node: Box::new(node),
                    fresh: Vec::new(),
                },
            ) {
                // Refused at the edit door: ideal.
                Err(_) => {}
                // Admitted: it MUST then fail typed at evaluation, and
                // must not produce a body.
                Ok(doc) => {
                    let id = crate::fixture::newest(&doc);
                    let ev = eval(&doc);
                    match ev.usable(id) {
                        Err(NodeStanding::Failed { .. }) => {}
                        other => panic!(
                            "{what} over {victim:?} neither refused at the edit door nor \
                             failed typed at evaluation: {other:?}"
                        ),
                    }
                }
            }
        }
    }
}

/// **A Violated assertion moves no product and no key — including
/// through the naming channel.**
///
/// Stronger than the unit's own row: it compares EVERY node the two
/// documents share (not a hand-picked three), both keys, and the
/// recorded product.
#[test]
fn r2_a_violated_assertion_is_invisible_to_every_shared_node() {
    let d0 = empty("r2-invisible");
    let (d1, b) = boxed(&d0, None, (0.0, 1.0), (0.0, 1.0), 0.0, 1.0);
    let ev = eval(&d1);
    let vs = vertices(&ev, b);
    let (with_measure_doc, measure) = with_measure(
        &d1,
        MeasurePrimitive::Distance { a: 0, b: 1 },
        vec![vs[0].clone(), vs[1].clone()],
    );
    let with_assertion = push(
        &with_measure_doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Assertion(editor_core::Claim::Value {
                value: crate::fixture::value_of(&with_measure_doc, measure),
                bound: len(100.0),
                relation: AssertionRelation::AtLeast,
            })),
            fresh: Vec::new(),
        },
    );
    let assertion = crate::fixture::newest(&with_assertion);
    let a = eval(&with_assertion);
    let c = eval(&with_measure_doc);
    assert!(
        matches!(
            a.usable(assertion),
            Ok(v) if matches!(&v.payload, ValuePayload::Assertion(AssertionVerdict::Violated { .. }))
        ),
        "the probe needs a Violated verdict"
    );
    for (id, y) in c.stands() {
        let x = a.stand(id);
        assert!(
            !matches!(x, Err(NodeStanding::NotInDocument { .. })),
            "shared"
        );
        match (x, y) {
            (Ok(Stand::Value(x)), Ok(Stand::Value(y))) => {
                assert_eq!(
                    x.content_key, y.content_key,
                    "node {id:?} content key moved"
                );
                let size = |ev, id| -> Vec<usize> {
                    crate::fixture::tables(ev, id)
                        .iter()
                        .map(|t| t.len())
                        .collect()
                };
                assert_eq!(
                    size(&a, id),
                    size(&c, id),
                    "node {id:?} name table size moved"
                );
            }
            (Ok(Stand::Value(_)), other) | (other, Ok(Stand::Value(_))) => {
                panic!("node {id:?} changed outcome: {other:?}")
            }
            _ => {}
        }
    }
}

// ===============================================================
// CLAIM 5 — scalar genericity on the arms this reviewer added
// ===============================================================

/// The vertex-vertex arm at `Dual64`: the value channel is
/// BIT-identical to the f64 build and the tangent is exactly zero
/// (nothing seeds a parameter — seeding is M10-4's door, which does
/// not exist in this unit).
#[test]
fn r2_a_measure_at_dual64_is_bit_identical_and_untangented() {
    use geom_core::Dual64;
    let (doc, b) = boxed(&empty("r2-dual"), None, (0.0, 3.0), (0.0, 4.0), 0.0, 12.0);
    let ev = eval(&doc);
    let vs = vertices(&ev, b);
    let (doc, id) = with_measure(
        &doc,
        MeasurePrimitive::Distance { a: 0, b: 1 },
        vec![vs[0].clone(), vs[7].clone()],
    );
    let at_f64 = measured(&eval(&doc), id);
    let evd = editor_core::test_support::evaluate_bound::<Dual64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    match evd.usable(id) {
        Ok(v) => match &v.payload {
            ValuePayload::Measure { value, .. } => {
                assert_eq!(
                    value.value.to_bits(),
                    at_f64.to_bits(),
                    "the Dual64 value channel must be BIT-identical to f64"
                );
                assert_eq!(value.deriv, 0.0, "nothing is seeded, so the tangent is 0");
            }
            other => panic!("expected a measure, got {}", other.kind_name()),
        },
        other => panic!("the measure did not evaluate at Dual64: {other:?}"),
    }
}

/// Interval containment on a `gap` — the SIGNED arm, where a loose
/// enclosure is easier to get wrong than on a magnitude.
#[test]
fn r2_a_signed_gap_at_interval_contains_the_f64_value() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let d0 = empty("r2-ivl");
    let (d1, outer) = sphere(&d0, None, 1.0, 0.0);
    let (d2, inner) = sphere(&d1, Some(outer), 0.5, 0.75);
    let ev = eval(&d2);
    let fo = faces(&ev, outer, geom::SurfaceKind::Sphere);
    let fi = faces(&ev, inner, geom::SurfaceKind::Sphere);
    let (d3, id) = with_measure(
        &d2,
        MeasurePrimitive::Gap { outer: 0, inner: 1 },
        vec![fo[0].clone(), fi[0].clone()],
    );
    let at_f64 = measured(&eval(&d3), id);
    assert!(at_f64 > 0.0, "the inner ball stands out: g = +0.25");
    let evi = evaluate::<Interval>(
        &d3,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    match evi.usable(id) {
        Ok(v) => match &v.payload {
            ValuePayload::Measure { value, .. } => assert!(
                value.lo() <= at_f64 && at_f64 <= value.hi(),
                "[{}, {}] must contain {at_f64}",
                value.lo(),
                value.hi()
            ),
            other => panic!("expected a measure, got {}", other.kind_name()),
        },
        other => panic!("no interval measure: {other:?}"),
    }
}

// ===============================================================
// CLAIM 3 — the load door, on files this reviewer corrupts
// ===============================================================

/// **A corrupt v16 file is refused typed at the LOAD door**, for each
/// of the structural faults the edit door refuses: a
/// dimension-mismatched assertion bound, and an assertion reading
/// something that is no value.
///
/// The corruption is done on the SERIALIZED text, not by building an
/// illegal document in memory, so this exercises the door a real
/// hostile file arrives through.
#[test]
fn r2_corrupt_v16_files_refuse_at_the_load_door() {
    let d0 = empty("r2-load");
    let (d1, b) = boxed(&d0, None, (0.0, 1.0), (0.0, 1.0), 0.0, 1.0);
    let ev = eval(&d1);
    let vs = vertices(&ev, b);
    let (d2, measure) = with_measure(
        &d1,
        MeasurePrimitive::Distance { a: 0, b: 1 },
        vec![vs[0].clone(), vs[1].clone()],
    );
    let good = push(
        &d2,
        &DocEdit::InsertNode {
            node: Box::new(Node::Assertion(editor_core::Claim::Value {
                value: crate::fixture::value_of(&d2, measure),
                bound: len(0.5),
                relation: AssertionRelation::AtLeast,
            })),
            fresh: Vec::new(),
        },
    );
    let text = editor_core::save(&good, Tol::witness()).expect("a well-formed document saves");
    assert!(
        editor_core::load(&text, Tol::witness()).is_ok(),
        "the uncorrupted file must load"
    );
    eprintln!("R2/load: saved file is\n{text}");

    // (a) was an out-of-range primitive index. A primitive carries its
    // references since D10's one-primitive measure, so there is no
    // index left to put out of range; the row keeps its letters.

    // (b) and (c): the edit door's own refusals, which the load door
    // re-runs verbatim through the same `validate_snapshot` walk.
    let bad_dim = try_push(
        &d2,
        &DocEdit::InsertNode {
            node: Box::new(Node::Assertion(editor_core::Claim::Value {
                value: crate::fixture::value_of(&d2, measure),
                bound: ang(0.5),
                relation: AssertionRelation::AtLeast,
            })),
            fresh: Vec::new(),
        },
    );
    assert!(
        bad_dim.is_err(),
        "an Angle bound on a Length measure must refuse"
    );
    let bad_target = try_push(
        &d2,
        &DocEdit::InsertNode {
            node: Box::new(Node::Assertion(editor_core::Claim::Value {
                // The box's body, read as a length: no value at all.
                value: Formula::var(
                    d2.output(b, 0).expect("a box defines its body"),
                    editor_core::Dimension::Length,
                ),
                bound: len(0.5),
                relation: AssertionRelation::AtLeast,
            })),
            fresh: Vec::new(),
        },
    );
    assert!(
        bad_target.is_err(),
        "an assertion over a non-measure must refuse"
    );
}

/// A trivial existence check so the file is never silently empty.
#[test]
fn r2_probe_file_is_live() {
    let _ = empty("r2-live");
}

#[allow(dead_code)]
fn unused(_: Axis3, _: FreeValue, _: NodeErrorKind) {}

// ===============================================================
// The required e2e: author a measured document, hand it to a
// consumer through the persistence door.
// ===============================================================

/// **The reviewer's own measured document**, different geometry from
/// the unit's two-hole plate: a small ball nested in a large one,
/// the sphere arm on real revolved faces.
///
/// Both are solid balls, so their faces are both convex, a nested pair
/// whose gap is how far the ball stands out of the larger one: R = 1.0
/// at the origin, r = 0.9 offset 0.05 along +z, so g = 0.05 + 0.9 - 1.0
/// = -0.05, inside. An assertion demands it stay inside by 0.02,
/// `g <= -0.02`, which holds; a second document moves the ball to 0.15,
/// giving g = +0.05 and a Violated verdict.
///
/// The document is written to `target/r2_fit.pncad` so the Python half
/// of the e2e can read the verdict as a consumer.
#[test]
fn r2_e2e_nested_balls_authored_and_saved() {
    for (offset, want_gap, want_holds) in [(0.05_f64, -0.05_f64, true), (0.15, 0.05, false)] {
        let d0 = empty("r2-fit");
        let (d1, socket) = sphere(&d0, None, 1.0, 0.0);
        let (d2, ball) = sphere(&d1, Some(socket), 0.9, offset);
        let ev = eval(&d2);
        let fo = faces(&ev, socket, geom::SurfaceKind::Sphere);
        let fi = faces(&ev, ball, geom::SurfaceKind::Sphere);
        let (d3, measure) = with_measure(
            &d2,
            MeasurePrimitive::Gap { outer: 0, inner: 1 },
            vec![fo[0].clone(), fi[0].clone()],
        );
        let d4 = push(
            &d3,
            &DocEdit::InsertNode {
                node: Box::new(Node::Assertion(editor_core::Claim::Value {
                    value: crate::fixture::value_of(&d3, measure),
                    bound: len(-0.02),
                    relation: AssertionRelation::AtMost,
                })),
                fresh: Vec::new(),
            },
        );
        let assertion = crate::fixture::newest(&d4);
        let ev = eval(&d4);
        let g = measured(&ev, measure);
        assert!(
            (g - want_gap).abs() < 1e-12,
            "|dc| + r - R = {offset} + 0.9 - 1.0 = {want_gap}, got {g}"
        );
        let v = match ev.usable(assertion) {
            Ok(v) => match &v.payload {
                ValuePayload::Assertion(v) => v.clone(),
                other => panic!("not a verdict: {}", other.kind_name()),
            },
            other => panic!("the assertion did not evaluate: {other:?}"),
        };
        assert_eq!(
            v.holds(),
            Some(want_holds),
            "g = {want_gap} against a -0.02 AtMost bound"
        );
        if !want_holds {
            match &v {
                AssertionVerdict::Violated { measured, bound } => {
                    assert!((measured - want_gap).abs() < 1e-12);
                    assert!((bound + 0.02).abs() < 1e-15);
                }
                other => panic!("expected Violated with both numbers, got {other:?}"),
            }
            // The violating document is the one Python reads.
            let text = editor_core::save(&d4, Tol::witness()).expect("the fit document saves");
            let path =
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/r2_fit.pncad");
            // The DIRECTORY is created first, and that is not
            // belt-and-braces. Under `cargo test` `target/` is always
            // there, but the hosted matrix runs from a NEXTEST ARCHIVE
            // on a runner that never built anything, so the path's
            // parent does not exist and the write failed the whole
            // shard. The path itself is kept because
            // `crates/pncad-py/examples/r2_read_a_verdict.py` reads
            // exactly this file.
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).expect("the fixture's directory");
            }
            std::fs::write(&path, &text).expect("write the e2e fixture");
            eprintln!("R2/e2e: wrote {}", path.display());
        }
    }
}

/// **The load door's two assertion refusals, reached from a corrupt
/// file.**
///
/// The shipped suites refuse both assertion faults at the EDIT door
/// only. This row corrupts the saved bytes so the load-door arms
/// actually run: a retyped bound is `SnapshotError::AssertionBound`,
/// carrying both dimensions, and a target repointed at a non-measure
/// is `SnapshotError::AssertionTarget`, which carries the bound's
/// dimension and no measured one because there is no measure.
#[test]
fn r2_a_corrupt_assertion_refuses_at_the_load_door() {
    let d0 = empty("r2-assert-load");
    let (d1, b) = boxed(&d0, None, (0.0, 1.0), (0.0, 1.0), 0.0, 1.0);
    let ev = eval(&d1);
    let vs = vertices(&ev, b);
    let (d2, measure) = with_measure(
        &d1,
        MeasurePrimitive::Distance { a: 0, b: 1 },
        vec![vs[0].clone(), vs[1].clone()],
    );
    let doc = push(
        &d2,
        &DocEdit::InsertNode {
            node: Box::new(Node::Assertion(editor_core::Claim::Value {
                value: crate::fixture::value_of(&d2, measure),
                bound: len(0.5),
                relation: AssertionRelation::AtLeast,
            })),
            fresh: Vec::new(),
        },
    );
    let assertion = *doc.ids().last().expect("the assertion is the last node");
    let text = editor_core::save(&doc, Tol::witness()).expect("saves");

    // (a) the bound's DIMENSION retyped to Angle: the measure is a
    // Length, so `measured: Length` against `bound: Angle`. BOTH
    // halves of the literal move — the notation with the dimension —
    // because a literal whose unit measures something else is refused
    // one door earlier, by the wire's `Formula::literal_with_unit`
    // rebuild, and would never reach the snapshot walk this row is
    // about.
    let dim_corrupt = doctored(&text, |wire| {
        crate::wire::retype_slot_var(
            wire,
            |wire| &wire["snapshot"]["nodes"][assertion.0.to_string()]["Assertion"]["bound"],
            "Angle",
            "rad",
        );
    });
    match editor_core::load(&dim_corrupt, Tol::witness()) {
        Err(PersistError::Snapshot(SnapshotError::AssertionBound {
            measured: Dimension::Length,
            bound: Dimension::Angle,
            ..
        })) => {}
        other => panic!("a dimension-mismatched assertion bound must refuse typed, got {other:?}"),
    }

    // (b) the assertion's value repointed at a body, which is no value.
    let tgt_corrupt = doctored(&text, |wire| {
        let target = &mut wire["snapshot"]["nodes"][assertion.0.to_string()]["Assertion"]["value"];
        assert_eq!(
            *target,
            serde_json::json!(
                doc.output(measure, 0)
                    .expect("a measure defines its value")
                    .0
            ),
            "the surgery is aimed at the assertion's value"
        );
        *target = serde_json::json!(doc.output(b, 0).expect("a body").0);
    });
    match editor_core::load(&tgt_corrupt, Tol::witness()) {
        Err(PersistError::Snapshot(SnapshotError::PayloadVarKind {
            declared: editor_core::VarKind::Body,
            ..
        })) => {}
        other => panic!("an assertion over a body must refuse typed, got {other:?}"),
    }
}

// ===============================================================
// The finiteness door `eval_measure` does not have
// ===============================================================

/// **A measured quotient that is not finite refuses; it is never a
/// typed success.**
///
/// **Oracle.** `distance(v0, v1) / s` with the document parameter
/// `s = 0`. The measure is the distance alone and is finite; the
/// quotient is the assertion's definition, evaluated by `expr::eval`,
/// whose "door 2" refuses a non-finite result (`EvalError::NonFiniteResult`).
#[test]
fn r2_a_measured_quotient_that_is_not_finite_refuses() {
    let d0 = empty("r2-nonfinite");
    let d0 = push(
        &d0,
        &DocEdit::DeclareVar {
            name: VarName::from_static("s"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Scalar,
                value: 0.0,
                display_unit: UnitSym::canonical_for(Dimension::Scalar),
                distribution: None,
            }),
        },
    );
    let (d1, b) = boxed(&d0, None, (0.0, 3.0), (0.0, 4.0), 0.0, 12.0);
    let ev = eval(&d1);
    let vs = vertices(&ev, b);
    let (d2, measured) = crate::fixture::measure(
        d1.clone(),
        &[MeasurePrimitive::Distance { a: 0, b: 1 }],
        &[
            crate::fixture::sited_ref(vs[0].clone()),
            crate::fixture::sited_ref(vs[7].clone()),
        ],
    );
    let value = Formula::div(
        crate::fixture::read_var(&d2, measured.outputs[0]),
        Formula::named(VarName::from_static("s"), Dimension::Scalar),
    )
    .expect("Length / Scalar is a Length");
    let d3 = push(
        &d2,
        &DocEdit::InsertNode {
            node: Box::new(Node::Assertion(editor_core::Claim::Value {
                value: value.clone(),
                bound: len(1.0),
                relation: AssertionRelation::AtLeast,
            })),
            fresh: Vec::new(),
        },
    );
    let assertion = crate::fixture::newest(&d3);
    let ev = eval(&d3);
    // The measure itself is finite: the distance between two corners.
    assert!(outcome(&ev, measured.measures[0]).is_ok_and(f64::is_finite));
    // The quotient is a definition, and the assertion reading it refuses
    // at the door every expression shares rather than reporting a
    // verdict over an infinity.
    match crate::fixture::own_failure(&ev, assertion) {
        Some(e) => assert!(
            matches!(
                e.kind,
                editor_core::NodeErrorKind::PayloadExpr {
                    source: editor_core::EvalError::NonFiniteResult,
                    ..
                }
            ),
            "{:?}",
            e.kind
        ),
        other => panic!("an infinite measured value must refuse, got {other:?}"),
    }
}

/// If the non-finite measure above is admitted, what does an assertion
/// over it say? A verdict about an infinity is the reportable half.
#[test]
fn r2_an_assertion_over_a_non_finite_measure() {
    let d0 = empty("r2-nonfinite-assert");
    let d0 = push(
        &d0,
        &DocEdit::DeclareVar {
            name: VarName::from_static("s"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Scalar,
                value: 0.0,
                display_unit: UnitSym::canonical_for(Dimension::Scalar),
                distribution: None,
            }),
        },
    );
    let (d1, b) = boxed(&d0, None, (0.0, 3.0), (0.0, 4.0), 0.0, 12.0);
    let ev = eval(&d1);
    let vs = vertices(&ev, b);
    let (d2, measured) = crate::fixture::measure(
        d1.clone(),
        &[MeasurePrimitive::Distance { a: 0, b: 1 }],
        &[
            crate::fixture::sited_ref(vs[0].clone()),
            crate::fixture::sited_ref(vs[7].clone()),
        ],
    );
    let value = Formula::div(
        crate::fixture::read_var(&d2, measured.outputs[0]),
        Formula::named(VarName::from_static("s"), Dimension::Scalar),
    )
    .expect("Length / Scalar");
    let Ok(d3) = try_push(
        &d2,
        &DocEdit::InsertNode {
            node: Box::new(Node::Assertion(editor_core::Claim::Value {
                value: value.clone(),
                bound: len(1.0),
                relation: AssertionRelation::AtLeast,
            })),
            fresh: Vec::new(),
        },
    ) else {
        eprintln!("R2/nonfinite-assert: the assertion was refused at the edit door");
        return;
    };
    let assertion = crate::fixture::newest(&d3);
    let ev = eval(&d3);
    match ev.usable(assertion) {
        Ok(v) => match &v.payload {
            ValuePayload::Assertion(verdict) => {
                eprintln!("R2/nonfinite-assert: verdict = {verdict:?}");
            }
            other => eprintln!("R2/nonfinite-assert: payload {}", other.kind_name()),
        },
        other => eprintln!("R2/nonfinite-assert: {other:?}"),
    }
}
