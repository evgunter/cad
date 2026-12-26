//! **An Euler operator that adds a half-edge to a minted curved face
//! mints that half-edge's pcurve row at the mint site.** The forcing
//! fixture is `split_edge_pcurve_rows`' minted cylinder-wall sheet: a
//! curved chart, so the face stores rows, and a ruling to grow struts
//! along — a line ON the cylinder, whose chart image has a closed form.
//!
//! The claim under every row is one sentence: `mev`, `mef` and `mekr`
//! leave no complete face half-minted. A face whose rows were complete
//! is complete after the op, with the rows the minting pass would
//! derive, or — where the closed-form lane cannot mint it as the
//! surgery leaves it — stores nothing; a face that stored no row still
//! stores none; a face that was already half-minted is left as found,
//! unless its only gaps are on loops a null edge holds open or the op
//! takes its last null edge off; and on a spline chart the op refuses
//! before it mutates. Doors that are not
//! these three can still leave a face half-minted, and the `kef` row
//! below is one. `mev_null`, whose edge has no carrier, holds its loop
//! open, and the null-edge rows at the end pin one door that releases
//! it: the edge's first description, which mints every loop no other
//! null edge holds open, and the whole face once none is left
//! (`topo::null`'s rows pin the other, an operator that cuts the edge
//! off the loop).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol};
use topo::construction::Construct;
use topo::construction::{MekrSite, MevSite};
use topo::pcurves::validate_pcurves;
use topo::test_support::{
    CylFrame, NullStrutListing, arc_chain_over_the_jump, cyl_arc_at, cyl_wall_sheet,
    kill_under_a_null_strut,
};
use topo::{Body, FaceKey, HalfEdgeKey, PcurveMintError, VertexKey};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// **A face a site mint left rowless reads loud at rest.** Tier 3
/// re-derives it and reports the refusal the minting pass, run next,
/// raises — one finding, the mint's own.
fn loud_at_rest(body: &mut Body<f64>) {
    let findings = validate_pcurves(body, band());
    let refused = topo::mint_pcurves(body, tol()).unwrap_err();
    assert_eq!(findings, vec![refused], "tier 3 reads the mint's refusal");
}

/// The ruling the struts grow along.
const UM: f64 = 0.8;

/// The minted wall sheet over `[0.2, 1.4] x [0, 1]` of the canonical
/// unit cylinder, with its bottom rim split at the ruling `UM` —
/// `split_edge` carries the rows, so the face is still complete — and
/// the vertex that split made.
fn wall() -> (Body<f64>, FaceKey, VertexKey) {
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (0.2, 1.4),
        (0.0, 1.0),
        tol(),
    );
    // The bottom rim is the one circle edge whose interval is `[0.2,
    // 1.4]`, the ascending one, whose parameter IS the azimuth.
    let rim = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let c = body
                .get_curve_geom(body.get_edge(e).unwrap().curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            matches!(c.carrier(), geom::Curve3::Circle(..)) && c.params() == (0.2, 1.4)
        })
        .unwrap();
    let split = body.split_edge(rim, UM, tol()).unwrap();
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    (body, face, split.vertex)
}

/// The cylinder's point at chart coordinates `(u, v)`.
fn at(u: f64, v: f64) -> Point3<f64> {
    CylFrame::canonical(1.0).at(u, v)
}

/// Every half-edge of every loop of `face`.
fn halves_of(body: &Body<f64>, face: FaceKey) -> Vec<HalfEdgeKey> {
    body.face(face)
        .unwrap()
        .loops()
        .map(|(lk, _, _)| lk)
        .filter_map(|lk| match body.get_loop(lk).unwrap().boundary {
            topo::LoopBoundary::Cycle { first } => Some(body.loop_cycle(first).unwrap()),
            topo::LoopBoundary::Empty { .. } => None,
        })
        .flatten()
        .collect()
}

/// The half-edge of `face` leaving `v` — one per vertex on these
/// fixtures' loops where it is asked.
fn leaving(body: &Body<f64>, face: FaceKey, v: VertexKey) -> HalfEdgeKey {
    let hit: Vec<_> = halves_of(body, face)
        .into_iter()
        .filter(|&he| body.get_half_edge(he).unwrap().start == v)
        .collect();
    assert_eq!(hit.len(), 1, "one half-edge of the face leaves {v:?}");
    hit[0]
}

/// `(rows stored, half-edges with no row)` over every loop of `face`.
fn rows_of(body: &Body<f64>, face: FaceKey) -> (usize, usize) {
    let halves = halves_of(body, face);
    let stored = halves
        .iter()
        .filter(|&&he| body.pcurve(he).is_some())
        .count();
    (stored, halves.len() - stored)
}

/// Every stored row of the body with its interval, image and
/// certificate, sorted — what "the pass rewrites the same bits" is
/// measured against.
fn rows_deep(body: &Body<f64>) -> Vec<String> {
    let mut out: Vec<String> = body
        .pcurves()
        .map(|(he, c)| {
            format!(
                "{he:?} {:?} {:?} {:?} {:?}",
                c.params(),
                c.pcurve(),
                c.certificate(),
                body.joint(he)
            )
        })
        .collect();
    out.sort();
    out
}

/// A strut up the ruling from the split vertex `m` to `(UM, 0.5)`.
fn strut(body: &mut Body<f64>, face: FaceKey, m: VertexKey) -> topo::construction::MevCreated {
    let he = leaving(body, face, m);
    body.mev_line(MevSite::Fan { he1: he, he2: he }, at(UM, 0.5), tol())
        .unwrap()
}

/// **`mev` mints its halves' rows.** A `mev_line` strut at a `Fan` site on the minted
/// wall's own loop leaves the face complete, and the tier-3 pcurve pass
/// with nothing to say.
#[test]
fn a_mev_on_a_minted_wall_leaves_the_face_complete() {
    let (mut body, face, m) = wall();
    let made = strut(&mut body, face, m);
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    assert!(body.pcurve(made.he_plus).is_some());
    assert!(body.pcurve(made.he_minus).is_some());
    assert_eq!(rows_of(&body, face), (7, 0));
}

/// **The rows the op mints are the minting pass's rows.** Running
/// `mint_pcurves` over the body a strut left rewrites every row with the
/// same bits — image, interval and certificate — so a caller that still
/// re-mints after the op keeps working, and its re-mint is a no-op.
#[test]
fn the_minted_rows_are_the_mint_passs_rows_byte_for_byte() {
    let (mut body, face, m) = wall();
    strut(&mut body, face, m);
    let minted = rows_deep(&body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(rows_deep(&body), minted);
}

/// **`mekr` mints its halves' rows too.** A ring on the wall — a strut
/// cut free of the boundary with `kemr`, and the face re-minted so it is
/// complete — is joined back to the outer loop along the ruling. The
/// merged loop is re-anchored at the new `he_plus`, and every row of it
/// is the pass's.
#[test]
fn a_mekr_on_a_minted_wall_leaves_the_face_complete() {
    let (mut body, face, m) = wall();
    let first = strut(&mut body, face, m);
    let p = first.vertex;
    let second = body
        .mev_line(
            MevSite::Fan {
                he1: first.he_minus,
                he2: first.he_minus,
            },
            at(UM, 0.8),
            tol(),
        )
        .unwrap();
    let ring = body.kemr(first.he_plus, first.he_minus).unwrap().ring;
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    assert_eq!(body.get_face(face).unwrap().rings, vec![ring]);

    let target = leaving(&body, face, m);
    let point = |v: VertexKey| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let made = body
        .mekr(
            MekrSite::Cycles {
                target,
                ring: second.he_plus,
            },
            geom_brep::EdgeCurveSpec::line_between(point(m), point(p)),
            tol(),
        )
        .unwrap();
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    assert!(body.pcurve(made.he_plus).is_some());
    assert!(body.pcurve(made.he_minus).is_some());
    assert_eq!(rows_of(&body, face), (9, 0));
    let minted = rows_deep(&body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(rows_deep(&body), minted);
}

/// **The op mints nothing onto an unminted face.** A wall whose rows
/// are detached stores none, and the op mints none onto it: an unminted
/// face is the finish's to complete, and a row minted onto it would
/// half-mint it the other way.
/// The seed face on the same cylinder keeps its rows, so the op's plan
/// runs; it reads the face it touches, not the body, and the seed
/// face's rows are exactly as they were.
#[test]
fn an_unminted_face_beside_a_minted_one_stays_rowless() {
    let (mut body, face, m) = wall();
    for he in halves_of(&body, face) {
        body.detach_pcurve(he);
    }
    let elsewhere = rows_deep(&body);
    assert!(!elsewhere.is_empty(), "the seed face keeps its rows");
    strut(&mut body, face, m);
    assert_eq!(rows_of(&body, face), (0, 7));
    assert_eq!(rows_deep(&body), elsewhere);
}

/// **A face with no half-edge at all is not a complete one.** A second
/// shell's seed face, put on the cylinder, is a lone vertex: every one
/// of its (zero) half-edges carries a row, and it stores none. A `mev`
/// growing a segment on it — a ruling, whose image the lane derives —
/// leaves it rowless: it was never minted, so it is the minting pass's.
#[test]
fn a_lone_vertex_face_on_a_minting_chart_stays_unminted() {
    let (mut body, _, _) = wall();
    let seed = body
        .mvfs(at(0.6, 0.2), geom_brep::FaceSense::ALONG)
        .unwrap();
    body.set_face_surface(
        seed.face,
        topo::construction::FaceSurface::New {
            surface: CylFrame::canonical(1.0).surface(geom_core::Tol::witness()),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let made = body
        .mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            at(0.6, 0.7),
            tol(),
        )
        .unwrap();
    assert!(body.pcurve(made.he_plus).is_none());
    assert_eq!(rows_of(&body, seed.face), (0, 2));
}

/// **A strut spliced before the loop's `first` is minted too.** Halves
/// inserted before `first` are the last ones the walk from `first`
/// reaches; the face is complete afterwards, with the pass's rows.
#[test]
fn a_strut_at_the_loops_first_half_edge_is_minted() {
    let (mut body, face, _) = wall();
    let outer = body.get_face(face).unwrap().outer;
    let topo::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the wall is bounded by a cycle")
    };
    let v = body.get_half_edge(first).unwrap().start;
    let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    // Along the ruling through `first`'s start, into the sheet.
    let rise = if p.z > 0.5 { -0.3 } else { 0.3 };
    let made = body
        .mev_line(
            MevSite::Fan {
                he1: first,
                he2: first,
            },
            p + geom_core::Vec3::new(0.0, 0.0, rise),
            tol(),
        )
        .unwrap();
    assert!(body.pcurve(made.he_plus).is_some());
    assert!(body.pcurve(made.he_minus).is_some());
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    let minted = rows_deep(&body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(rows_deep(&body), minted);
}

/// **A carrier whose ends meet the chart and whose middle leaves it.**
/// An arc from the split vertex up the ruling, bowing radially outward
/// in the plane of the axis: its chart image is the vertical segment
/// between its ends, so the branch walk accepts it, and the
/// certification — the image mapped back through the cylinder against
/// the arc — refuses it. The face is left storing nothing, as for a
/// carrier the walk refuses, and never half-minted; at rest, tier 3
/// re-derives it and reads the mint's refusal.
#[test]
fn a_strut_that_bows_off_the_chart_between_its_ends_leaves_the_face_unminted() {
    let (mut body, face, m) = wall();
    let he = leaving(&body, face, m);
    let pm = *body.get_point(body.get_vertex(m).unwrap().point).unwrap();
    let outward = geom_core::Vec3::new(UM.cos(), UM.sin(), 0.0);
    let up = geom_core::Vec3::unit_z();
    let (half, inset) = (0.25, 0.2);
    let centre = pm + up * half - outward * inset;
    let (from_c, to_c) = (pm - centre, (pm + up * (2.0 * half)) - centre);
    let radius = from_c.norm();
    let axis = from_c.cross(to_c).normalize();
    let theta = 2.0 * (half / inset).atan();
    let carrier = geom::Curve3::circle(
        centre,
        axis,
        geom_core::Size::fixture(radius),
        from_c / radius,
    );
    let end = carrier.eval(theta);
    let spec =
        geom_brep::EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(carrier), 0.0, theta)
            .unwrap();
    body.mev(MevSite::Fan { he1: he, he2: he }, end, spec, tol())
        .unwrap();
    assert_eq!(rows_of(&body, face), (0, 7));
    loud_at_rest(&mut body);
}

/// **A half-minted face is left as found.** It is already the defect
/// the pass reports; the op cannot pin its new rows against a
/// neighbour with none, so it mints nothing on it and moves no image
/// it holds. Every joint the splice leaves keeps its element; the one
/// it re-links — into the half the strut is spliced before, whose
/// predecessor is now the strut — has no element, since a joint's
/// element is its two images'. The pass then names the new halves
/// beside the one that was already missing.
#[test]
fn a_half_minted_face_is_left_as_found() {
    let (mut body, face, m) = wall();
    let dropped = halves_of(&body, face)[0];
    body.detach_pcurve(dropped);
    let relinked = leaving(&body, face, m);
    let others = |body: &Body<f64>| -> Vec<String> {
        let tag = format!("{relinked:?} ");
        rows_deep(body)
            .into_iter()
            .filter(|row| !row.starts_with(&tag))
            .collect()
    };
    let image = |body: &Body<f64>| format!("{:?}", body.pcurve(relinked));
    let (others_before, image_before) = (others(&body), image(&body));
    let made = strut(&mut body, face, m);
    assert_eq!(
        others(&body),
        others_before,
        "every other row and element stands"
    );
    assert_eq!(
        image(&body),
        image_before,
        "the re-linked half keeps its image"
    );
    assert_eq!(
        body.joint(relinked),
        None,
        "and its joint, re-linked, has no element"
    );
    let mut missing: Vec<HalfEdgeKey> = validate_pcurves(&body, band())
        .into_iter()
        .map(|f| match f {
            PcurveMintError::MissingCache { half_edge } => half_edge,
            other => panic!("only missing rows are reported, got {other:?}"),
        })
        .collect();
    missing.sort();
    let mut want = vec![dropped, made.he_plus, made.he_minus];
    want.sort();
    assert_eq!(missing, want);
}

/// **A carrier off the chart leaves the face unminted, never
/// half-minted.** A strut whose straight line leaves the cylinder has
/// no chart image that certifies on the wall, so the wall as the op
/// leaves it has no closed-form row set: it stores nothing, and at
/// rest tier 3 and the pass, re-run over the result, both refuse it
/// loudly, with one refusal.
#[test]
fn a_mev_whose_carrier_leaves_the_chart_leaves_the_face_unminted() {
    let (mut body, face, m) = wall();
    let he = leaving(&body, face, m);
    body.mev_line(MevSite::Fan { he1: he, he2: he }, at(1.2, 0.5), tol())
        .unwrap();
    assert_eq!(rows_of(&body, face), (0, 7));
    loud_at_rest(&mut body);
}

/// A lone vertex inside the minted wall: a strut up the ruling cut free
/// of the boundary with `kemr` leaves its far end `p` as an EMPTY ring.
/// The face is re-minted so the map holds no row of a killed half, and
/// is complete: a ring with no half-edge holds no row to miss.
fn lone_ring(body: &mut Body<f64>, face: FaceKey, m: VertexKey) -> (topo::LoopKey, VertexKey) {
    let s = strut(body, face, m);
    let ring = body.kemr(s.he_plus, s.he_minus).unwrap().ring;
    assert!(matches!(
        body.get_loop(ring).unwrap().boundary,
        topo::LoopBoundary::Empty { .. }
    ));
    topo::mint_pcurves(body, tol()).unwrap();
    assert_eq!(validate_pcurves(body, band()), vec![]);
    assert_eq!(rows_of(body, face), (5, 0));
    (ring, s.vertex)
}

/// **`mev` at a `Lone` site mints its halves' rows.** A strut grown from
/// the wall's lone-vertex ring up the ruling turns the ring into the
/// two-half cycle `p → q → p`; the face stays complete, and its rows are
/// the pass's.
#[test]
fn a_mev_at_a_lone_vertex_ring_of_a_minted_wall_leaves_the_face_complete() {
    let (mut body, face, m) = wall();
    let (ring, _) = lone_ring(&mut body, face, m);
    let made = body
        .mev_line(MevSite::Lone { r#loop: ring }, at(UM, 0.8), tol())
        .unwrap();
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    assert!(body.pcurve(made.he_plus).is_some());
    assert!(body.pcurve(made.he_minus).is_some());
    assert_eq!(rows_of(&body, face), (7, 0));
    let minted = rows_deep(&body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(rows_deep(&body), minted);
}

/// **`mef` at a `Lone` site mints both pieces' rows.** The rim circle
/// through the wall's lone vertex closes on itself there, and `mef`
/// splits the ring along it: the wall keeps the plus half as a one-half
/// ring, the new face — on the wall's own chart — gets the minus half as
/// its outer loop. Each one-half loop closes by one whole period of the
/// chart, and both faces are complete with the pass's rows. (The circle
/// runs off the sheet's `u` span; the rows read only the chart, so the
/// fixture is a pcurve fixture and asks nothing else of the body.)
#[test]
fn a_mef_closing_a_rim_circle_at_a_lone_vertex_mints_both_pieces() {
    let (mut body, face, m) = wall();
    let (ring, _) = lone_ring(&mut body, face, m);
    let frame = CylFrame::canonical(1.0);
    let carrier = geom::Curve3::circle(
        Point3::new(0.0, 0.0, 0.5),
        frame.axis,
        geom_core::Size::fixture(1.0),
        frame.radial(UM),
    );
    let spec = geom_brep::EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(carrier),
        0.0,
        core::f64::consts::TAU,
    )
    .unwrap();
    let made = body
        .mef(
            topo::construction::MefSite::Lone { r#loop: ring },
            spec,
            topo::construction::FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    assert!(body.pcurve(made.he_plus).is_some());
    assert!(body.pcurve(made.he_minus).is_some());
    assert_eq!(rows_of(&body, face), (6, 0));
    assert_eq!(rows_of(&body, made.face), (1, 0));
    let minted = rows_deep(&body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(rows_deep(&body), minted);
}

/// A ring on the minted wall with two half-edges: a strut up the ruling
/// with a second strut from its tip, the first cut away with `kemr`. The
/// face is re-minted, so it is complete with a two-half ring.
fn two_half_ring(body: &mut Body<f64>, face: FaceKey, m: VertexKey) -> topo::LoopKey {
    let first = strut(body, face, m);
    body.mev_line(
        MevSite::Fan {
            he1: first.he_minus,
            he2: first.he_minus,
        },
        at(UM, 0.8),
        tol(),
    )
    .unwrap();
    let ring = body.kemr(first.he_plus, first.he_minus).unwrap().ring;
    topo::mint_pcurves(body, tol()).unwrap();
    assert_eq!(validate_pcurves(body, band()), vec![]);
    assert_eq!(rows_of(body, face), (7, 0));
    ring
}

/// The first half-edge of `face`'s outer loop.
fn outer_first(body: &Body<f64>, face: FaceKey) -> HalfEdgeKey {
    let outer = body.get_face(face).unwrap().outer;
    let topo::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the wall is bounded by a cycle")
    };
    first
}

/// **A loop the op does not touch keeps its rows.** A strut on the outer
/// loop of a wall carrying a two-half ring re-mints the outer loop and
/// leaves the ring's rows as they were, and the face's rows are still
/// the pass's, byte for byte.
#[test]
fn a_strut_beside_a_ring_keeps_the_rings_rows() {
    let (mut body, face, m) = wall();
    let ring = two_half_ring(&mut body, face, m);
    let topo::LoopBoundary::Cycle { first } = body.get_loop(ring).unwrap().boundary else {
        panic!("the ring is a cycle")
    };
    let ring_rows = |body: &Body<f64>| -> Vec<String> {
        body.loop_cycle(first)
            .unwrap()
            .into_iter()
            .map(|he| {
                let row = body.pcurve(he).unwrap();
                format!(
                    "{:?} {:?} {:?} {:?}",
                    row.params(),
                    row.pcurve(),
                    row.certificate(),
                    body.joint(he)
                )
            })
            .collect()
    };
    let before = ring_rows(&body);
    let o = outer_first(&body, face);
    let v = body.get_half_edge(o).unwrap().start;
    let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let rise = if p.z > 0.5 { -0.3 } else { 0.3 };
    body.mev_line(
        MevSite::Fan { he1: o, he2: o },
        p + geom_core::Vec3::new(0.0, 0.0, rise),
        tol(),
    )
    .unwrap();
    assert_eq!(ring_rows(&body), before);
    assert_eq!(rows_of(&body, face), (9, 0));
    let minted = rows_deep(&body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(rows_deep(&body), minted);
}

/// **A face the op clears is cleared whole, rings included.** A secant
/// strut on the outer loop of a wall carrying a two-half ring leaves the
/// wall with no closed-form row set: every row goes, the ring's with the
/// outer loop's, and the face is unminted rather than half-minted — and
/// loud at rest.
#[test]
fn a_secant_strut_beside_a_ring_clears_the_ring_too() {
    let (mut body, face, m) = wall();
    two_half_ring(&mut body, face, m);
    let first = outer_first(&body, face);
    body.mev_line(
        MevSite::Fan {
            he1: first,
            he2: first,
        },
        at(1.2, 0.5),
        tol(),
    )
    .unwrap();
    assert_eq!(rows_of(&body, face), (0, 9));
    loud_at_rest(&mut body);
}

/// **`mekr` across the chart's principal azimuth cut.** The wall sheet
/// spans azimuth `[4.2, 5.2]`, across the cut at `3π/2` where the
/// closed-form image's principal branch wraps. A ring whose halves
/// straddle it — a strut up the ruling at `4.6`, an arc along the
/// parallel to `4.8`, the strut cut away with `kemr` — is joined to the
/// outer loop at `4.8`. The merged loop, walked from its new `first`,
/// pins the ring's halves on the branch the outer loop reaches them on,
/// and every row is the pass's, byte for byte.
#[test]
fn a_mekr_across_the_principal_azimuth_cut_mints_the_passs_rows() {
    let (ua, ub) = (4.6_f64, 4.8_f64);
    let frame = CylFrame::canonical(1.0);
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(&mut body, frame, (4.2, 5.2), (0.0, 1.0), tol());
    let rim = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let c = body
                .get_curve_geom(body.get_edge(e).unwrap().curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            matches!(c.carrier(), geom::Curve3::Circle(..)) && c.params() == (4.2, 5.2)
        })
        .unwrap();
    let ma = body.split_edge(rim, ua, tol()).unwrap();
    let mb = body.split_edge(ma.new_edge, ub, tol()).unwrap();
    let he = leaving(&body, face, ma.vertex);
    let s = body
        .mev_line(MevSite::Fan { he1: he, he2: he }, frame.at(ua, 0.5), tol())
        .unwrap();
    let circle = geom::Curve3::circle(
        Point3::new(0.0, 0.0, 0.5),
        frame.axis,
        geom_core::Size::fixture(1.0),
        frame.radial(ua),
    );
    let q = circle.eval(ub - ua);
    let arc = body
        .mev(
            MevSite::Fan {
                he1: s.he_minus,
                he2: s.he_minus,
            },
            q,
            geom_brep::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(circle),
                0.0,
                ub - ua,
            )
            .unwrap(),
            tol(),
        )
        .unwrap();
    body.kemr(s.he_plus, s.he_minus).unwrap();
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(validate_pcurves(&body, band()), vec![]);

    let target = leaving(&body, face, mb.vertex);
    let from = *body
        .get_point(body.get_vertex(mb.vertex).unwrap().point)
        .unwrap();
    let made = body
        .mekr(
            MekrSite::Cycles {
                target,
                ring: arc.he_minus,
            },
            geom_brep::EdgeCurveSpec::line_between(from, q),
            tol(),
        )
        .unwrap();
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    assert!(body.pcurve(made.he_plus).is_some());
    assert_eq!(rows_of(&body, face), (10, 0));
    let minted = rows_deep(&body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(rows_deep(&body), minted);
}

/// **A secant strut, then killed, leaves the wall unminted until the
/// pass runs.** The strut clears the complete wall — it has no
/// closed-form row set with the strut in it — and killing the strut,
/// by `kemr` or by `kev`, does not bring the rows back: no operator
/// re-mints a face that stores nothing. While the strut stands, the
/// at-rest validation names the strut by its tip; once it is gone,
/// tier 3 names the rowless wall `Unminted`, its rows derivable. The
/// finish's completion is what derives them.
#[test]
fn a_secant_strut_then_killed_leaves_the_wall_unminted_until_the_pass() {
    for kill in ["kemr", "kev"] {
        let (mut body, face, m) = wall();
        let he = leaving(&body, face, m);
        let s = body
            .mev_line(MevSite::Fan { he1: he, he2: he }, at(1.2, 0.5), tol())
            .unwrap();
        assert_eq!(rows_of(&body, face), (0, 7), "{kill}");
        assert_eq!(
            topo::validate_geometric(&body, tol()),
            Err(vec![topo::ValidationError::ScaffoldingStrutVertex {
                vertex: s.vertex
            }]),
            "{kill}: the at-rest validation names the standing strut"
        );
        if kill == "kemr" {
            body.kemr(s.he_plus, s.he_minus).unwrap();
        } else {
            // The strut kill, from its base: the tip dies with no fan.
            body.kev(s.he_plus).unwrap();
        }
        assert_eq!(rows_of(&body, face), (0, 5), "{kill}");
        assert_eq!(
            validate_pcurves(&body, band()),
            vec![PcurveMintError::Unminted { face }],
            "{kill}: at rest, the rowless wall's rows derive"
        );
        topo::mint_pcurves(&mut body, tol()).unwrap();
        assert_eq!(rows_of(&body, face), (5, 0), "{kill}");
    }
}

/// **`kef` merging a complete face into an unminted one on its chart
/// leaves the survivor half-minted.** `kef` is not a minting operator:
/// it moves the dying face's rows onto the survivor, whose own
/// half-edges had none. The wall split along a ruling by `mef` is two
/// complete faces; the new one's rows are detached, and `kef` on the old
/// face's side of the chord kills the old face into it. The pass names
/// every half-edge of the survivor that arrived without a row — the
/// state `PcurveMintError::MissingCache` lists `kef` among the doors of.
#[test]
fn kef_merging_a_complete_face_into_an_unminted_one_leaves_it_half_minted() {
    let (mut body, face, m) = wall();
    // The top rim, split where the ruling through `m` meets it.
    let want_at = at(UM, 1.0);
    let (rim, t) = body
        .edges()
        .map(|(e, _)| e)
        .find_map(|e| {
            let c = body
                .get_curve_geom(body.get_edge(e).unwrap().curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            let (t0, t1) = c.params();
            let geom::Curve3::Circle(the_circle @ geom::Circle { .. }) = *c.carrier() else {
                return None;
            };
            let frame = the_circle.frame();
            let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            let d = want_at - center;
            let angle = d.dot(axis.cross(u_ref)).atan2(d.dot(u_ref));
            let tau = core::f64::consts::TAU;
            let (lo, hi) = (t0.min(t1), t0.max(t1));
            let t = angle + tau * ((lo - angle) / tau).ceil();
            (center.z == 1.0 && t < hi).then_some((e, t))
        })
        .unwrap();
    let top = body.split_edge(rim, t, tol()).unwrap().vertex;
    let (he1, he2) = (leaving(&body, face, m), leaving(&body, face, top));
    let point = |v: VertexKey| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let chord = geom_brep::EdgeCurveSpec::line_between(point(m), point(top));
    let made = body
        .mef(
            topo::construction::MefSite::Chords { he1, he2 },
            chord,
            topo::construction::FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    assert_eq!(
        rows_of(&body, made.face),
        (4, 0),
        "the ruling mef mints both pieces"
    );
    let unminted: Vec<HalfEdgeKey> = halves_of(&body, made.face);
    for &he in &unminted {
        body.detach_pcurve(he).unwrap();
    }
    assert_eq!(
        validate_pcurves(&body, band()),
        vec![PcurveMintError::Unminted { face: made.face }]
    );
    body.kef(made.he_plus).unwrap();
    let mut want: Vec<HalfEdgeKey> = unminted
        .into_iter()
        .filter(|&he| he != made.he_minus)
        .collect();
    want.sort();
    let mut missing: Vec<HalfEdgeKey> = validate_pcurves(&body, band())
        .into_iter()
        .map(|f| match f {
            PcurveMintError::MissingCache { half_edge } => half_edge,
            other => panic!("only missing rows are reported, got {other:?}"),
        })
        .collect();
    missing.sort();
    assert!(!want.is_empty());
    assert_eq!(missing, want);
}

/// The findings `validate_pcurves` reports on `body`, each a missing
/// row, as their half-edges sorted.
fn missing_rows(body: &Body<f64>) -> Vec<HalfEdgeKey> {
    let mut missing: Vec<HalfEdgeKey> = validate_pcurves(body, band())
        .into_iter()
        .map(|f| match f {
            PcurveMintError::MissingCache { half_edge } => half_edge,
            other => panic!("only missing rows are reported, got {other:?}"),
        })
        .collect();
    missing.sort();
    missing
}

/// A strut up the ruling from `m`, then a null strut at its tip: the
/// wall missing exactly the null edge's two rows, the null edge, and
/// the tip's point.
fn null_strut_at_tip(
    body: &mut Body<f64>,
    face: FaceKey,
    m: VertexKey,
) -> (topo::construction::MevCreated, Point3<f64>) {
    let tip = strut(body, face, m).vertex;
    let he = leaving(body, face, tip);
    let null = body
        .mev_null(
            MevSite::Fan { he1: he, he2: he },
            topo::construction::NewVertexSide::Above,
        )
        .unwrap();
    let mut want = vec![null.he_plus, null.he_minus];
    want.sort();
    assert_eq!(
        missing_rows(body),
        want,
        "mev_null leaves the wall missing its two rows"
    );
    let p = *body.get_point(body.get_vertex(tip).unwrap().point).unwrap();
    (null, p)
}

/// The cylinder's own circle at the tip's height, once round from the
/// tip: a closed carrier ON the chart, whose image is the `u` line
/// `v = 0.5`, so it describes an edge whose two ends are one point.
fn circle_through_tip() -> geom_brep::EdgeCurveSpec<f64> {
    let frame = CylFrame::canonical(1.0);
    let carrier = geom::Curve3::circle(
        frame.origin + frame.axis * 0.5,
        frame.axis,
        geom_core::Size::fixture(frame.radius),
        frame.u_ref,
    );
    geom_brep::EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(carrier),
        UM,
        UM + core::f64::consts::TAU,
    )
    .unwrap()
}

/// **A null edge's first description completes the face `mev_null`
/// left it on.** The null strut leaves the minted wall missing its two
/// rows; `set_edge_curve` gives it a carrier on the chart, and the wall
/// leaves complete, with the minting pass's rows.
#[test]
fn a_null_edges_first_description_completes_the_wall() {
    let (mut body, face, m) = wall();
    let (null, _) = null_strut_at_tip(&mut body, face, m);
    body.set_edge_curve(null.edge, circle_through_tip(), tol())
        .unwrap();
    assert_eq!(
        missing_rows(&body),
        vec![],
        "the description mints both rows"
    );
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    assert_eq!(rows_of(&body, face), (9, 0));
    let minted = rows_deep(&body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(rows_deep(&body), minted, "the rows are the pass's");
}

/// **A carrier off the chart leaves the wall rowless, never
/// half-minted.** Described by a unit circle through the tip,
/// which leaves the cylinder, the wall has no closed-form row set, and
/// the description gives it the answer an Euler operator gives it: it
/// stores nothing.
#[test]
fn a_null_edge_described_off_the_chart_leaves_the_wall_rowless() {
    let (mut body, face, m) = wall();
    let (null, p) = null_strut_at_tip(&mut body, face, m);
    body.set_edge_curve(null.edge, topo::test_support::unit_circle_from(p), tol())
        .unwrap();
    assert_eq!(rows_of(&body, face), (0, 9));
    loud_at_rest(&mut body);
}

/// **On a half-minted face a certified edge's restatement leaves every row
/// as found, and a curve given to it drops that edge's own.** On a wall
/// missing one row of the edge, the edge restated under its own description
/// moves no row. Given a curve, though it has the numbers of the stored one,
/// the edge stores no image, and no other half's image moves: the door asks
/// nothing of whether two curves are one.
#[test]
fn a_second_description_leaves_no_row_but_what_it_restates() {
    let (mut body, face, m) = wall();
    let (null, _) = null_strut_at_tip(&mut body, face, m);
    body.set_edge_curve(null.edge, circle_through_tip(), tol())
        .unwrap();
    body.detach_pcurve(null.he_plus).unwrap();
    let before = rows_deep(&body);
    let stored = body
        .get_curve_geom(body.get_edge(null.edge).unwrap().curve)
        .and_then(topo::CurveGeom::certified)
        .unwrap()
        .restated_spec();
    body.restate_stored_edge(null.edge, stored.description, tol())
        .unwrap();
    assert_eq!(rows_deep(&body), before);
    assert_eq!(missing_rows(&body), vec![null.he_plus]);

    let own = [null.he_plus, null.he_minus];
    let others = |body: &Body<f64>| {
        body.pcurves()
            .filter(|(h, _)| !own.contains(h))
            .map(|(h, row)| format!("{h:?} {row:?}"))
            .collect::<Vec<_>>()
    };
    let kept = others(&body);
    body.set_edge_curve(null.edge, circle_through_tip(), tol())
        .unwrap();
    assert!(own.iter().all(|&h| body.pcurve(h).is_none()));
    assert_eq!(others(&body), kept);
}

/// The bottom rim's piece `(0.2, UM)` after [`wall`]'s split.
fn rim_piece(body: &Body<f64>) -> topo::EdgeKey {
    body.edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let c = body
                .get_curve_geom(body.get_edge(e).unwrap().curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            matches!(c.carrier(), geom::Curve3::Circle(..)) && c.params() == (0.2, UM)
        })
        .unwrap()
}

/// **A certified edge's re-parameterization re-mints its faces, and a
/// later operator walks the re-minted rows.** The wall's rim piece
/// `(0.2, UM)` is re-described by the same circle under a reference
/// direction turned `+0.1` rad, so its interval is `(0.1, UM - 0.1)`:
/// the same points, other parameters. Every face its halves are on
/// leaves with the pass's rows, and so does the wall after a strut at
/// the split vertex, whose site mint keeps the rim's images. Where the
/// description kept the rim's old rows, tier 3 read `RowInterval` and a
/// failed certificate on both halves, and the strut kept them.
#[test]
fn a_re_parameterized_certified_edge_re_mints_its_faces() {
    let (mut body, face, m) = wall();
    let rim = rim_piece(&body);
    let frame = CylFrame::canonical(1.0);
    let carrier = geom::Curve3::circle(
        frame.origin,
        frame.axis,
        geom_core::Size::fixture(frame.radius),
        frame.radial(0.1),
    );
    let spec = geom_brep::EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(carrier),
        0.1,
        UM - 0.1,
    )
    .unwrap();
    body.set_edge_curve(rim, spec, tol()).unwrap();
    let is_the_pass_s = |body: &Body<f64>, door: &str| {
        assert_eq!(validate_pcurves(body, band()), vec![], "{door}: tier 3");
        let kept = rows_deep(body);
        let mut minted = body.clone();
        topo::mint_pcurves(&mut minted, tol()).unwrap();
        assert_eq!(rows_deep(&minted), kept, "{door}: the rows are the pass's");
    };
    is_the_pass_s(&body, "re-description");
    strut(&mut body, face, m);
    is_the_pass_s(&body, "re-description, then a strut");
}
/// **A carrier that keeps its ends but not its trace re-mints the
/// face.** The strut up the ruling from `(UM, 0)` to `(UM, 0.5)` is
/// re-described by an arc through the same two points at the same two
/// parameters, bowing outward off the cylinder in the plane of the
/// ruling: its ends read as the line's, its interior does not. The wall
/// is re-minted, and the arc leaving the chart leaves it rowless, loud
/// at rest. Where the description kept the strut's rows, the wall kept
/// the line's images.
#[test]
fn a_carrier_that_keeps_its_ends_but_not_its_trace_re_mints_the_face() {
    let (mut body, face, m) = wall();
    let made = strut(&mut body, face, m);
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    let (p0, p1) = (at(UM, 0.0), at(UM, 0.5));
    let frame = CylFrame::canonical(1.0);
    let radius = 0.25 / 0.25_f64.sin();
    let center = p0.lerp(p1, 0.5) + frame.radial(UM) * (radius * 0.25_f64.cos());
    let u_ref = (p0 - center) / radius;
    let arc = |axis: geom_core::Vec3<f64>| {
        geom::Curve3::Circle(geom::Circle::new(
            geom::Frame::new(center, axis, u_ref),
            geom_core::Size::fixture(radius),
        ))
    };
    let axis = frame.axis.cross(frame.radial(UM));
    let carrier = if arc(axis).eval(0.5).distance(p1) < 1e-12 {
        arc(axis)
    } else {
        arc(-axis)
    };
    assert!(
        carrier.eval(0.5).distance(p1) < 1e-12,
        "the arc ends at the strut's tip"
    );
    let (t0, t1) = body
        .get_curve_geom(body.get_edge(made.edge).unwrap().curve)
        .and_then(topo::CurveGeom::certified)
        .unwrap()
        .params();
    assert_eq!((t0, t1), (0.0, 0.5), "the strut's interval is the arc's");
    let spec =
        geom_brep::EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(carrier), 0.0, 0.5)
            .unwrap();
    body.set_edge_curve(made.edge, spec, tol()).unwrap();
    assert_eq!(
        rows_of(&body, face).0,
        0,
        "the wall is re-minted, and stores nothing"
    );
    loud_at_rest(&mut body);
}

/// The cylinder's own circle at height `v`, once round from the ruling
/// `UM`: a closed carrier on the chart, for a null edge at `(UM, v)`.
fn circle_at(v: f64) -> geom_brep::EdgeCurveSpec<f64> {
    let frame = CylFrame::canonical(1.0);
    let carrier = geom::Curve3::circle(
        frame.origin + frame.axis * v,
        frame.axis,
        geom_core::Size::fixture(frame.radius),
        frame.u_ref,
    );
    geom_brep::EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(carrier),
        UM,
        UM + core::f64::consts::TAU,
    )
    .unwrap()
}

/// A null strut at the vertex `he` leaves.
fn null_at(body: &mut Body<f64>, he: HalfEdgeKey) -> topo::construction::MevCreated {
    body.mev_null(
        MevSite::Fan { he1: he, he2: he },
        topo::construction::NewVertexSide::Above,
    )
    .unwrap()
}

/// **Two null edges on one wall: the second description re-mints it.**
/// Two struts up the ruling, to `(UM, 0.5)` and on to `(UM, 0.8)`, and a
/// null strut at each tip. Describing the first leaves the wall as
/// found — the other null edge's halves have no carrier yet — and
/// describing the second re-mints it whole, the first's halves
/// included, with the minting pass's rows.
#[test]
fn two_null_edges_on_one_wall_complete_it_at_the_second_description() {
    let (mut body, face, m) = wall();
    let first = strut(&mut body, face, m);
    let second = body
        .mev_line(
            MevSite::Fan {
                he1: first.he_minus,
                he2: first.he_minus,
            },
            at(UM, 0.8),
            tol(),
        )
        .unwrap();
    assert_eq!(missing_rows(&body), vec![]);
    let upper = null_at(&mut body, second.he_minus);
    let lower = null_at(&mut body, first.he_minus);
    let mut four = vec![upper.he_plus, upper.he_minus, lower.he_plus, lower.he_minus];
    four.sort();
    assert_eq!(
        missing_rows(&body),
        four,
        "two null edges, four missing rows"
    );

    body.set_edge_curve(upper.edge, circle_at(0.8), tol())
        .unwrap();
    assert_eq!(
        missing_rows(&body),
        four,
        "a null edge left on the wall defers the re-mint"
    );
    body.set_edge_curve(lower.edge, circle_at(0.5), tol())
        .unwrap();
    assert_eq!(
        missing_rows(&body),
        vec![],
        "the last description completes it"
    );
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    let minted = rows_deep(&body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(rows_deep(&body), minted, "the rows are the pass's");
}

/// **An operator on the half-minted wall, then the description.** A
/// `mev_line` strut from a corner of the sheet while the null strut
/// waits: the operator leaves the half-minted wall as found, so its own
/// halves arrive rowless, and the description re-mints the wall whole —
/// those halves included — with the minting pass's rows.
#[test]
fn a_description_after_an_operator_on_the_half_minted_wall_completes_it() {
    let (mut body, face, m) = wall();
    let (null, _) = null_strut_at_tip(&mut body, face, m);
    let corner = outer_first(&body, face);
    let v = body.get_half_edge(corner).unwrap().start;
    let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let rise = if p.z > 0.5 { -0.3 } else { 0.3 };
    let made = body
        .mev_line(
            MevSite::Fan {
                he1: corner,
                he2: corner,
            },
            p + geom_core::Vec3::new(0.0, 0.0, rise),
            tol(),
        )
        .unwrap();
    let mut four = vec![null.he_plus, null.he_minus, made.he_plus, made.he_minus];
    four.sort();
    assert_eq!(
        missing_rows(&body),
        four,
        "the operator leaves the half-minted wall as found"
    );

    body.set_edge_curve(null.edge, circle_through_tip(), tol())
        .unwrap();
    assert_eq!(missing_rows(&body), vec![], "the description completes it");
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    let minted = rows_deep(&body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(rows_deep(&body), minted, "the rows are the pass's");
}

/// **The description that leaves no null edge on a face re-mints it
/// whatever else it misses.** A wall carrying a two-half ring, one
/// ring half's row detached — a gap no null edge holds — and a null
/// strut at a corner of the outer loop. Describing the strut leaves no
/// null edge on the wall, so the description walks every loop and
/// mints what it misses: the wall leaves complete, the ring's gap filled, with the
/// minting pass's rows.
#[test]
fn a_description_that_leaves_no_null_edge_completes_a_wall_with_another_gap() {
    let (mut body, face, m) = wall();
    let ring = two_half_ring(&mut body, face, m);
    let topo::LoopBoundary::Cycle { first: on_ring } = body.get_loop(ring).unwrap().boundary else {
        panic!("the ring is a cycle")
    };
    assert!(body.detach_pcurve(on_ring).is_some());
    let corner = outer_first(&body, face);
    let v = body.get_half_edge(corner).unwrap().start;
    let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let null = null_at(&mut body, corner);
    let mut three = vec![on_ring, null.he_plus, null.he_minus];
    three.sort();
    assert_eq!(
        missing_rows(&body),
        three,
        "the ring's detached row and the null strut's two"
    );

    let frame = CylFrame::canonical(1.0);
    let carrier = geom::Curve3::circle(
        frame.origin + frame.axis * p.z,
        frame.axis,
        geom_core::Size::fixture(frame.radius),
        frame.u_ref,
    );
    let azimuth = p.y.atan2(p.x);
    let round = geom_brep::EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(carrier),
        azimuth,
        azimuth + core::f64::consts::TAU,
    )
    .unwrap();
    body.set_edge_curve(null.edge, round, tol()).unwrap();
    assert_eq!(
        missing_rows(&body),
        vec![],
        "the description completes the wall, the ring's gap included"
    );
    assert_eq!(rows_of(&body, face), (9, 0));
    let minted = rows_deep(&body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(rows_deep(&body), minted, "the rows are the pass's");
}

/// **A never-minted wall stays rowless.** A wall storing no row is the
/// minting pass's: a null edge described on it mints nothing onto it,
/// and the seed face beside it keeps its rows.
#[test]
fn a_null_edge_described_on_an_unminted_wall_leaves_it_rowless() {
    let (mut body, face, m) = wall();
    for he in halves_of(&body, face) {
        body.detach_pcurve(he);
    }
    let elsewhere = rows_deep(&body);
    assert!(!elsewhere.is_empty(), "the seed face keeps its rows");
    let tip = strut(&mut body, face, m).vertex;
    let he = leaving(&body, face, tip);
    let null = null_at(&mut body, he);
    body.set_edge_curve(null.edge, circle_through_tip(), tol())
        .unwrap();
    assert_eq!(rows_of(&body, face), (0, 9));
    assert_eq!(rows_deep(&body), elsewhere);
}

/// **A kill that gives a listed null member its first description
/// completes the wall**, as `set_edge_curve` does: the null edge's
/// halves leave with rows, and the rows are the minting pass's.
#[test]
fn a_kill_that_describes_a_null_member_completes_the_wall() {
    let (mut body, face, null, toward_tip, listed) = kill_under_a_null_strut(tol());
    body.kev_describing(toward_tip, &listed, tol()).unwrap();
    assert_eq!(
        missing_rows(&body),
        vec![],
        "the kill's description mints the null member's rows"
    );
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    assert!(body.pcurve(null.he_plus).is_some());
    assert!(body.pcurve(null.he_minus).is_some());
    assert_eq!(rows_of(&body, face), (7, 0));
    let minted = live_rows_deep(&body, face);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(
        live_rows_deep(&body, face),
        minted,
        "the rows are the pass's"
    );
}

/// [`rows_deep`] over the half-edges `face`'s loops hold: a kill
/// leaves its killed halves' rows in the map (the stale-row
/// consequence, `topo::pcurves`' module docs), which the pass clears.
fn live_rows_deep(body: &Body<f64>, face: FaceKey) -> Vec<String> {
    let mut out: Vec<String> = halves_of(body, face)
        .into_iter()
        .map(|he| {
            let c = body.pcurve(he).unwrap();
            format!(
                "{he:?} {:?} {:?} {:?} {:?}",
                c.params(),
                c.pcurve(),
                c.certificate(),
                body.joint(he)
            )
        })
        .collect();
    out.sort();
    out
}

/// The joint element of every half-edge `face`'s loops hold, sorted.
fn live_joints(body: &Body<f64>, face: FaceKey) -> Vec<String> {
    let mut out: Vec<String> = halves_of(body, face)
        .into_iter()
        .map(|he| format!("{he:?} {:?}", body.joint(he).unwrap()))
        .collect();
    out.sort();
    out
}

/// **Every listed member is walked under the curve the kill installs.**
/// The tip carries a second strut on up the ruling beside the null
/// strut, and the kill lists both: the null edge with the ruling line
/// from `m` to its far end, the upper strut with the ruling line from
/// `m` to `(UM, 0.8)`. The wall leaves complete with the pass's rows;
/// walked under the upper strut's stored carrier, which still starts
/// at the dying tip, the loop would not close.
#[test]
fn a_kill_that_describes_a_null_member_beside_a_certified_one_completes_the_wall() {
    let (mut body, face, m) = wall();
    let made = strut(&mut body, face, m);
    let he = leaving(&body, face, made.vertex);
    let upper = body
        .mev_line(MevSite::Fan { he1: he, he2: he }, at(UM, 0.8), tol())
        .unwrap();
    let he = if body.get_half_edge(upper.he_plus).unwrap().start == made.vertex {
        upper.he_plus
    } else {
        upper.he_minus
    };
    let null = null_at(&mut body, he);
    let toward_tip = if body.get_half_edge(made.he_plus).unwrap().start == m {
        made.he_plus
    } else {
        made.he_minus
    };
    let listed: Vec<_> = body
        .kev_merged_members(toward_tip)
        .unwrap()
        .into_iter()
        .map(|member| {
            (
                member.edge,
                geom_brep::EdgeCurveSpec::line_between(member.start, member.end),
            )
        })
        .collect();
    let mut edges: Vec<_> = listed.iter().map(|(e, _)| *e).collect();
    edges.sort();
    let mut want = vec![null.edge, upper.edge];
    want.sort();
    assert_eq!(
        edges, want,
        "the tip's fan is the upper strut and the null edge"
    );
    body.kev_describing(toward_tip, &listed, tol()).unwrap();
    assert_eq!(missing_rows(&body), vec![]);
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    assert_eq!(rows_of(&body, face), (9, 0));
    let minted = live_rows_deep(&body, face);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(
        live_rows_deep(&body, face),
        minted,
        "the rows are the pass's"
    );
}

/// The minted wall sheet over `[0.2, 1.4] x [0, 1]` with its side
/// ruling `u = 0.2` split at mid-height, and the half that kills the
/// lower side segment toward the split: a general kill across the wall
/// and the seed face, merging the split vertex into the bottom corner.
///
/// Returns the body, the wall, the seed face, that half and the split
/// vertex.
fn side_split() -> (Body<f64>, FaceKey, FaceKey, HalfEdgeKey, VertexKey) {
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (0.2, 1.4),
        (0.0, 1.0),
        tol(),
    );
    let point = |body: &Body<f64>, he: HalfEdgeKey| {
        topo::readback::vertex_point(body, body.get_half_edge(he).unwrap().start).unwrap()
    };
    let near = |p: Point3<f64>, q: Point3<f64>| (p - q).norm() < 1e-9;
    let corner = at(0.2, 0.0);
    let up = body
        .half_edges()
        .map(|(h, _)| h)
        .find(|&h| {
            let next = body.get_half_edge(h).unwrap().next;
            near(point(&body, h), corner) && near(point(&body, next), at(0.2, 1.0))
        })
        .expect("the wall has a side ruling at u = 0.2");
    let side = body.get_half_edge(up).unwrap().edge;
    let (t0, t1) = body
        .get_curve_geom(body.get_edge(side).unwrap().curve)
        .and_then(topo::CurveGeom::certified)
        .unwrap()
        .params();
    let mid = body
        .split_edge(side, 0.5 * (t0 + t1), tol())
        .unwrap()
        .vertex;
    assert_eq!(
        validate_pcurves(&body, band()),
        vec![],
        "the split carries the rows"
    );
    let toward_mid = body
        .half_edges()
        .map(|(h, _)| h)
        .find(|&h| {
            let he = body.get_half_edge(h).unwrap();
            body.get_half_edge(he.next).unwrap().start == mid && near(point(&body, h), corner)
        })
        .expect("the lower side segment has a half from the corner to the split");
    let face_of = |body: &Body<f64>, he: HalfEdgeKey| {
        let lk = body.get_half_edge(he).unwrap().parent_loop;
        body.get_loop(lk).unwrap().face
    };
    let seed = face_of(&body, body.mate(toward_mid).unwrap());
    assert_ne!(
        seed,
        face_of(&body, toward_mid),
        "the side lies between two faces"
    );
    (body, face, seed, toward_mid, mid)
}

/// Every member `kill` merges, each with the line between its merged
/// ends.
fn merged_as_lines(body: &Body<f64>, kill: HalfEdgeKey) -> NullStrutListing {
    body.kev_merged_members(kill)
        .unwrap()
        .into_iter()
        .map(|member| {
            (
                member.edge,
                geom_brep::EdgeCurveSpec::line_between(member.start, member.end),
            )
        })
        .collect()
}

/// [`side_split`] with a null strut at the split vertex, the kill
/// listing both merged members — the null strut and the upper side
/// segment. (PR 4010's review probe P3.)
///
/// Returns the body, the wall, the seed face, the half that kills the
/// lower segment toward the split, and the listing.
fn side_split_under_a_null_strut() -> (Body<f64>, FaceKey, FaceKey, HalfEdgeKey, NullStrutListing) {
    let (mut body, face, seed, toward_mid, mid) = side_split();
    let at_mid = leaving(&body, face, mid);
    let null = null_at(&mut body, at_mid);
    let listed = merged_as_lines(&body, toward_mid);
    assert_eq!(
        listed.len(),
        2,
        "the split vertex's fan is the null strut and the upper segment"
    );
    assert!(listed.iter().any(|(e, _)| *e == null.edge));
    (body, face, seed, toward_mid, listed)
}

/// **A kill that re-describes a certified member re-mints its far face
/// too.** [`side_split_under_a_null_strut`]: the upper side segment's
/// end moves down to the corner, and its half on the seed face — which
/// no null member's half is on — is re-derived over the interval it now
/// spans, so both faces leave with the pass's rows.
#[test]
fn a_kill_that_re_describes_a_certified_member_re_mints_its_far_face() {
    let (mut body, face, seed, toward_mid, listed) = side_split_under_a_null_strut();
    body.kev_describing(toward_mid, &listed, tol()).unwrap();
    assert_eq!(
        validate_pcurves(&body, band()),
        vec![],
        "tier 3, both faces"
    );
    let minted = [face, seed].map(|f| live_rows_deep(&body, f));
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(
        [face, seed].map(|f| live_rows_deep(&body, f)),
        minted,
        "the rows are the pass's, on the wall and the seed face"
    );
}

/// **A certified member alone re-mints both its faces.** [`side_split`]
/// with no null strut: the kill's one merged member is the upper side
/// segment, certified, whose halves lie on the wall and the seed face,
/// and no null member's half is on either. Its end moves down to the
/// corner, so each face is re-derived over the interval the segment now
/// spans, and both leave with the pass's rows.
#[test]
fn a_kill_that_re_describes_only_a_certified_member_re_mints_both_its_faces() {
    let (mut body, face, seed, toward_mid, _) = side_split();
    let listed = merged_as_lines(&body, toward_mid);
    let [(upper, _)] = listed.as_slice() else {
        panic!("the split vertex's fan is the upper segment alone: {listed:?}")
    };
    let e = body.get_edge(*upper).unwrap();
    let faces = [e.he_plus, e.he_minus].map(|h| {
        let lk = body.get_half_edge(h).unwrap().parent_loop;
        body.get_loop(lk).unwrap().face
    });
    assert!(
        faces == [face, seed] || faces == [seed, face],
        "the upper segment's halves are on the wall and the seed face: {faces:?}"
    );
    assert!(
        body.get_curve_geom(e.curve)
            .and_then(topo::CurveGeom::certified)
            .is_some(),
        "the upper segment is certified"
    );
    body.kev_describing(toward_mid, &listed, tol()).unwrap();
    assert_eq!(
        validate_pcurves(&body, band()),
        vec![],
        "tier 3, both faces"
    );
    let minted = [face, seed].map(|f| live_rows_deep(&body, f));
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(
        [face, seed].map(|f| live_rows_deep(&body, f)),
        minted,
        "the rows are the pass's, on the wall and the seed face"
    );
}

/// The minted wall over `[4.2, 5.4] x [0, 1]` — across `3π/2`, where
/// the chart's principal branch jumps a period, so the loop's images sit
/// on two branches and its elements carry the jump — split by a
/// `mef_chord` up the ruling `u = 4.5`. The chord's plus half is the old
/// loop's `first` (`MefCreated::he_plus`). Returns the body, the old
/// face and the chord.
fn chord_across_the_branch_jump() -> (Body<f64>, FaceKey, topo::construction::MefCreated) {
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (4.2, 5.4),
        (0.0, 1.0),
        tol(),
    );
    // The ascending bottom rim's parameter is the azimuth; the top rim
    // runs on the reversed axis from `u = 5.4`, so `u = 4.5` is `0.9`.
    let mut rims: Vec<(topo::EdgeKey, bool)> = body
        .edges()
        .filter_map(|(e, _)| {
            let c = body
                .get_curve_geom(body.get_edge(e).unwrap().curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            matches!(c.carrier(), geom::Curve3::Circle(..)).then_some((e, c.params().0 != 0.0))
        })
        .collect();
    rims.sort_by_key(|&(_, bottom)| !bottom);
    let [(bottom, true), (top, false)] = rims[..] else {
        panic!("the wall has one bottom rim and one top rim: {rims:?}");
    };
    let bottom = body.split_edge(bottom, 4.5, tol()).unwrap().vertex;
    let top = body.split_edge(top, 0.9, tol()).unwrap().vertex;
    let (he1, he2) = (leaving(&body, face, bottom), leaving(&body, face, top));
    let made = body
        .mef_chord(topo::construction::MefSite::Chords { he1, he2 }, tol())
        .unwrap();
    let outer = body.get_face(face).unwrap().outer;
    assert_eq!(
        body.get_loop(outer).unwrap().boundary,
        topo::LoopBoundary::Cycle {
            first: made.he_plus
        },
        "the chord's plus half anchors the old loop"
    );
    assert_eq!(validate_pcurves(&body, band()), vec![]);
    (body, face, made)
}

/// **A kill whose dead half was a minted loop's `first` keeps the
/// pass's rows.** `kef` of the chord (`he_minus`'s new face dies, and
/// the dead `he_plus` anchored the old loop) re-anchors the surviving
/// loop at `next(he_plus)` and keeps every image it finds, writing the
/// sum of the two elements it bridges on each joint it makes: no stored
/// byte depends on which half-edge is `first`, so the pass, walking from
/// the new `first`, writes the same images and elements.
#[test]
fn a_kef_whose_dead_half_anchored_the_loop_keeps_the_pass_rows() {
    let (mut body, face, made) = chord_across_the_branch_jump();
    body.kef(made.he_minus).unwrap();
    assert_eq!(rows_of(&body, face), (6, 0), "the merged wall is complete");
    assert_eq!(validate_pcurves(&body, band()), vec![], "its rows certify");
    let kept = live_rows_deep(&body, face);
    let joints = live_joints(&body, face);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(
        live_rows_deep(&body, face),
        kept,
        "the rows the kill kept are the pass's"
    );
    assert_eq!(
        live_joints(&body, face),
        joints,
        "the elements the kill summed are the pass's"
    );
}

/// [`a_kef_whose_dead_half_anchored_the_loop_keeps_the_pass_rows`]
/// through the band twin, which re-mints the surviving face only where
/// the remnant's rows do not stand: here they stand (one chart), so it
/// keeps the same rows.
#[test]
fn a_kef_minting_whose_dead_half_anchored_the_loop_keeps_the_pass_rows() {
    let (mut body, face, made) = chord_across_the_branch_jump();
    body.kef_minting(made.he_minus, tol()).unwrap();
    assert_eq!(rows_of(&body, face), (6, 0), "the merged wall is complete");
    let kept = live_rows_deep(&body, face);
    let joints = live_joints(&body, face);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(
        live_rows_deep(&body, face),
        kept,
        "the rows the kill kept are the pass's"
    );
    assert_eq!(
        live_joints(&body, face),
        joints,
        "the elements the kill summed are the pass's"
    );
}

/// The rows a kill left on `face` are the pass's: images and elements
/// alike, and tier 3 reads them clean.
fn kept_rows_are_the_pass_s(mut body: Body<f64>, face: FaceKey, door: &str) {
    assert_eq!(validate_pcurves(&body, band()), vec![], "{door}: tier 3");
    let kept = live_rows_deep(&body, face);
    let joints = live_joints(&body, face);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    assert_eq!(
        live_rows_deep(&body, face),
        kept,
        "{door}: the rows are the pass's"
    );
    assert_eq!(
        live_joints(&body, face),
        joints,
        "{door}: the elements are the pass's"
    );
}

/// **A `kev` strut sums its two bridged elements.** Killing `q → t`
/// from `q` (the tip `t` dangles) bridges `t → q`'s predecessor onto
/// `q → s`: the new joint's element is `e(q → t) · e(q → s)`, a period
/// one way then the other — the identity the pass decides there, which
/// neither element alone is.
#[test]
fn a_kev_strut_writes_the_sum_of_two_periods() {
    let (mut body, face, _, q_t) = arc_chain_over_the_jump(tol());
    body.kev(q_t[0]).unwrap();
    kept_rows_are_the_pass_s(body, face, "kev strut");
}

/// **A `kev` mirror re-mints the member it re-describes.** Killing
/// `q → t` from the tip's side (`t → q`, whose start dangles) merges `q`
/// into `t`, so `s → q` re-describes as the arc from `5.1` to `5.35`: its
/// end moves, and its rows are re-derived over the interval it now
/// spans. The joint the kill bridges is the turn at `t` from that arc
/// onto its own mate, `e(q → t) · e(q → s)`: a period one way then the
/// other, the identity the pass decides there, which neither element
/// alone is.
#[test]
fn a_kev_mirror_re_mints_the_member_it_re_describes() {
    let (mut body, face, s_q, q_t) = arc_chain_over_the_jump(tol());
    let members = body.kev_merged_members(q_t[1]).unwrap();
    let edge = body.get_half_edge(s_q[0]).unwrap().edge;
    assert_eq!(
        members.iter().map(|m| m.edge).collect::<Vec<_>>(),
        vec![edge],
        "the merged fan is the arc `s → q`"
    );
    body.kev_describing(q_t[1], &[(edge, cyl_arc_at(0.5, 5.1, 5.35))], tol())
        .unwrap();
    assert!(
        body.joint(s_q[1]).is_some(),
        "the kill writes the bridged element"
    );
    kept_rows_are_the_pass_s(body, face, "kev mirror");
}

/// **A later operator walks the rows the kill re-minted.** After the
/// [`a_kev_mirror_re_mints_the_member_it_re_describes`] kill, a strut up
/// the ruling from `s` runs the site mint over the loop the re-described
/// arc is on, which keeps the arc's images; the wall leaves with the
/// pass's rows. Where the kill kept the arc's old rows, the strut's
/// site mint keeps them too, and tier 3 reads them stale.
#[test]
fn a_strut_after_a_kev_mirror_keeps_the_re_minted_rows() {
    let (mut body, face, s_q, q_t) = arc_chain_over_the_jump(tol());
    let edge = body.get_half_edge(s_q[0]).unwrap().edge;
    body.kev_describing(q_t[1], &[(edge, cyl_arc_at(0.5, 5.1, 5.35))], tol())
        .unwrap();
    let he = s_q[0];
    body.mev_line(MevSite::Fan { he1: he, he2: he }, at(5.1, 0.7), tol())
        .unwrap();
    kept_rows_are_the_pass_s(body, face, "kev mirror, then a strut");
}

/// **A `kemr` sums each side's bridged elements.** Killing the arc
/// `s → q` cuts the chain's far arc free as a ring `[q → t, t → q]`,
/// closed at `q` by `e(q → s) · e(q → t)`, a period one way then the
/// other; the outer side joins the strut's two halves at `s`.
#[test]
fn a_kemr_writes_the_sum_of_two_periods_on_each_side() {
    let (mut body, face, s_q, _) = arc_chain_over_the_jump(tol());
    body.kemr(s_q[0], s_q[1]).unwrap();
    assert_eq!(rows_of(&body, face), (9, 0), "both loops are complete");
    kept_rows_are_the_pass_s(body, face, "kemr");
}

/// **A kill that crosses a closed carrier whole sums its turn.** Up the
/// wall's ruling a strut ends at a tip, and a null strut there, described
/// as the cylinder's own circle once round, is a closed carrier whose two
/// vertices hold one point. A strut on from its far vertex makes killing
/// it a general unsplice, which crosses each of its halves whole: the
/// joint it bridges on each side carries that half's turn, a period
/// round the chart (`turn_element`), summed with the elements either
/// side. The rows the kill leaves are the pass's, and tier 3 reads them
/// clean.
#[test]
fn a_kill_across_a_closed_carrier_sums_its_turn() {
    let (mut body, face, m) = wall();
    let first = strut(&mut body, face, m);
    let ring = null_at(&mut body, first.he_minus);
    body.set_edge_curve(ring.edge, circle_at(0.5), tol())
        .unwrap();
    body.mev_line(
        MevSite::Fan {
            he1: ring.he_minus,
            he2: ring.he_minus,
        },
        at(UM, 0.8),
        tol(),
    )
    .unwrap();
    assert_eq!(validate_pcurves(&body, band()), vec![], "before the kill");
    body.kev_describing(ring.he_plus, &[], tol()).unwrap();
    kept_rows_are_the_pass_s(body, face, "kev across a closed carrier");
}
