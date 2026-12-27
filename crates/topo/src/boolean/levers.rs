//! **The boolean's test levers** (`topo::test_support` re-exports them):
//! the doors a row outside the engine reads the pipeline's insides
//! through, each a reading of one stage the public doors do not stop
//! at. Built only for tests and the `test-support` feature.

use crate::body::Body;

/// `host` holding `cavity` as [`crate::insert_void`] would graft it,
/// without the revert's refusal: `cavity`'s every face side reversed
/// and no sheet re-paired, so coincident edges on one line land each
/// bounding the complement of its own wedge.
///
/// # Panics
///
/// Where `solid` does not resolve in `host`, or `cavity` holds other
/// than one solid.
#[must_use]
#[allow(clippy::panic)]
pub fn grafted_reverted_unrefused<T: geom_brep::ScalarLanes>(
    host: &Body<T>,
    solid: crate::SolidKey,
    cavity: &Body<T>,
) -> Body<T> {
    let mut out = host.clone();
    if let Err(e) =
        crate::boolean::combine::graft_solids_disjoint(&mut out, &[solid], &cavity.reverted())
    {
        panic!("the graft refused: {e:?}");
    }
    out
}

/// Which bridge a graft ran ([`take_graft_bridges`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraftBridge {
    /// Re-certified every carrier against the destination.
    Recertify,
    /// Carried the source's certificates, handles rewritten.
    RemapKeys,
}

/// The bridge of every graft this thread ran since the last call,
/// in call order, draining the record.
pub fn take_graft_bridges() -> Vec<GraftBridge> {
    crate::boolean::combine::take_bridges()
        .into_iter()
        .map(|b| match b {
            crate::boolean::combine::BridgeKind::Recertify => GraftBridge::Recertify,
            crate::boolean::combine::BridgeKind::RemapKeys => GraftBridge::RemapKeys,
        })
        .collect()
}

/// Runs `f` with every boolean on this thread taking its vertex
/// pairs, and each pair's crossing records, in reverse order, and
/// returns how many reductions inside [`ops_under_test`] held two
/// crossing pairs at one vertex: a row that asserts the same results
/// both ways round reads that count to know it was not vacuous.
pub fn with_vertex_pairs_reversed<R>(f: impl FnOnce() -> R) -> (R, usize) {
    crate::boolean::insert::with_vertex_pairs_reversed(f)
}

/// Runs `f` as the ops a row tests, apart from the booleans that
/// built their operands ([`with_vertex_pairs_reversed`]).
pub fn ops_under_test<R>(f: impl FnOnce() -> R) -> R {
    crate::boolean::insert::ops_under_test(f)
}

/// The two operand clones as the boolean's join leaves them, and
/// the interior-loop guard's verdict on them.
#[derive(Debug)]
pub struct JoinedOperands {
    /// The A operand as the join leaves it.
    pub a: Body<f64>,
    /// The B operand as the join leaves it.
    pub b: Body<f64>,
    /// The interior-loop guard's verdict, which the pipeline raises
    /// on the built body after tier validation, and this door does
    /// not raise.
    pub interior_loops: Result<(), crate::BooleanError>,
}

/// The boolean pipeline through its join: both operand clones with
/// every null edge killed, before the finish
/// (`boolean::through_the_join`). `None` where the pipeline answers
/// without a join to stop at.
///
/// # Errors
///
/// The pipeline's refusal on the way to its join.
pub fn boolean_through_the_join(
    op: crate::BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
    tol: geom_core::Tol,
) -> Result<Option<JoinedOperands>, crate::BooleanError> {
    crate::boolean::through_the_join(op, a, b, tol)
}

/// The join's own refusal of `op` under `decls`
/// (`boolean::join_refusal`): `None` where the join connects.
///
/// # Errors
///
/// The reduction's refusal.
pub fn boolean_join_refusal(
    op: crate::BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
    tol: geom_core::Tol,
) -> Result<Option<crate::BooleanError>, crate::BooleanError> {
    crate::boolean::join_refusal(op, a, b, tol)
}

/// The operand's maximal-faces gate (F7) alone, at `tol`'s band —
/// for a body below tier 3, which no boolean door takes, so the
/// gate's own reading of it stays measurable
/// (`boolean::maximal_faces_gate`).
///
/// # Errors
///
/// The gate's refusal.
pub fn maximal_faces_gate(
    body: &Body<f64>,
    operand: crate::Operand,
    tol: geom_core::Tol,
) -> Result<(), crate::BooleanError> {
    crate::boolean::maximal_faces_gate(body, operand, tol)
}

/// A foot that a germ's mint handed on, and the one its section reads at
/// the germ's own point ([`handed_feet`]).
#[derive(Clone, Copy, Debug)]
pub struct HandedFoot<T: geom_core::Real> {
    /// The operand whose clone holds the germ's half-edge.
    pub operand: crate::Operand,
    /// Whether the germ runs along an edge of one operand.
    pub along_an_edge: bool,
    /// The foot the germ holds.
    pub handed: geom_brep::SiteFoot<T>,
    /// The section's reading at the germ's point.
    pub afresh: geom_brep::SiteFoot<T>,
}

/// Every foot the mints of `op`'s reduction handed on
/// (`boolean::ops::handed_feet`).
///
/// # Errors
///
/// The reduction's refusal, and a germ that is off its section.
pub fn handed_feet<T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy>(
    op: crate::BooleanOp,
    a: &Body<T>,
    b: &Body<T>,
    tol: geom_core::Tol,
) -> Result<Vec<HandedFoot<T>>, crate::BooleanError> {
    crate::boolean::ops::handed_feet(op, a, b, tol)
}

/// Every segment the join of `op` builds, one-site loops included:
/// the pair-record count and each segment's two germ sites
/// (`boolean::section_segment_sites`).
/// `None` where the reduction registers no pair.
///
/// # Errors
///
/// The reduction's refusal, or the matcher's.
pub fn boolean_segment_sites(
    op: crate::BooleanOp,
    a: &crate::AtRestBody<f64>,
    b: &crate::AtRestBody<f64>,
    tol: geom_core::Tol,
) -> Result<Option<crate::boolean::SegmentSites>, crate::BooleanError> {
    crate::boolean::section_segment_sites(op, a, b, tol)
}

/// **The section certificate's per-pair report** on the crossings
/// path: every in-scope pair of `a` × `b` whose boxes overlap, read
/// as the interior-loop guard reads it over the glue door and the
/// reduction `op` would run (the glued pairs exempt), as
/// `(A face, B face, outcome)`. The outcome is `Ok` with each
/// component's witness (`Unbounded`, `Essential(F|G)`, `Out(F|G)`,
/// `LoneEvented`) or `Err` with the refusal (`Reach`, `Tangent(..)`,
/// `Loop`, `Undecided`, `LoneVertex`, `Unread`), spelled by `Debug`.
///
/// # Errors
///
/// The reduction's own refusals.
pub fn section_report(
    op: crate::BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
    tol: geom_core::Tol,
) -> Result<Vec<(crate::FaceKey, crate::FaceKey, String)>, crate::BooleanError> {
    Ok(crate::boolean::section_report(op, a, b, tol)?
        .into_iter()
        .map(|p| (p.a_face, p.b_face, format!("{:?}", p.verdict)))
        .collect())
}

/// The face pairs that a boolean of `a` and `b` reads for glue, for
/// sections, for point touches and for nodes, in that order, each
/// through its door's own search.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: forwards to the box reads and
// reads no bracket of its own
pub fn doors_pairs<T: crate::props::AtRestPolicy + geom_core::Bounds>(
    a: &Body<T>,
    b: &Body<T>,
    band: geom_core::Band,
) -> [Vec<(crate::FaceKey, crate::FaceKey)>; 4] {
    let [a, b] = [a, b].map(|body| crate::face_boxes::Indexed::fresh(body, band));
    super::glue::doors_pairs(&a, &b)
}

/// The no-crossings path's certificates on `a` × `b` — the sphere
/// extent scan, then the section pass — as that path runs them over
/// `op`'s glue door and reduction, whatever the crossing layer
/// found. `Ok` with the number of sphere cut-ins the scan asked for
/// and the number of refusals held for the `On` verdict (pairs the
/// reduction settled one carrier), which this door does not run.
///
/// # Errors
///
/// The glue door's and the reduction's refusals, and either
/// certificate's.
pub fn no_crossings_certificates(
    op: crate::BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
    tol: geom_core::Tol,
) -> Result<(usize, usize), crate::BooleanError> {
    crate::boolean::no_crossings_certificates(op, a, b, tol)
}

/// **The section pass's per-pair report on the no-crossings path**,
/// spelled as [`section_report`]'s: every pair the pass examines,
/// read as the pass reads it over `op`'s glue door and reduction,
/// as `(A face, B face, outcome)`.
///
/// # Errors
///
/// The glue door's and the reduction's refusals.
pub fn no_crossings_section_report(
    op: crate::BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
    tol: geom_core::Tol,
) -> Result<Vec<(crate::FaceKey, crate::FaceKey, String)>, crate::BooleanError> {
    Ok(crate::boolean::no_crossings_section_report(op, a, b, tol)?
        .into_iter()
        .map(|p| (p.a_face, p.b_face, format!("{:?}", p.verdict)))
        .collect())
}

/// **The section certificate as if the sweep had found nothing**,
/// spelled as [`section_report`]'s: every pair the no-crossings pass
/// would examine, no pair exempt and no event. No production path
/// reads it; a certificate arm's rows take it to reach the no-event
/// decision on a pose the crossing layer would see. `coincident` is the
/// face pairs taken as settled one carrier and glued, A's face first: those
/// are not read.
///
/// # Errors
///
/// The box builder's own errors.
pub fn no_event_section_report(
    a: &Body<f64>,
    b: &Body<f64>,
    coincident: &[(crate::FaceKey, crate::FaceKey)],
    tol: geom_core::Tol,
) -> Result<Vec<(crate::FaceKey, crate::FaceKey, String)>, crate::BooleanError> {
    Ok(
        crate::boolean::no_event_section_report(a, b, coincident, tol)?
            .into_iter()
            .map(|p| (p.a_face, p.b_face, format!("{:?}", p.verdict)))
            .collect(),
    )
}

/// **The interior-loop guard's reading of two carriers, with no
/// faces**: the section certificate's classification through the
/// march door, over the reach `ball`, which two cylinders
/// read as the operation's region, then its per-pair
/// rule with no event, no face describing one sheet and no witness
/// placed, spelled by `Debug` as [`section_report`]'s outcomes are.
/// A component the rule clears without a face clears here; any other
/// refuses undecided.
#[must_use]
pub fn section_verdict(
    f: &geom::Surface<f64>,
    g: &geom::Surface<f64>,
    ball: geom_brep::ExtentBall<f64>,
    band: geom_core::Band,
) -> String {
    use crate::boolean::section_cert::{Sheet, certify_section_pair, classify};
    let section = classify(
        f,
        g,
        &geom_brep::Reach::Ball(ball),
        Some(ball),
        Some(geom_brep::SsiLane::marched()),
        band,
    );
    format!(
        "{:?}",
        certify_section_pair(&section, false, band, |_| Sheet::Not, |_, _| [None, None])
    )
}

/// Does `face` lift to one sheet for the section certificate's W2
/// (`boolean::ops::ChartCache::describes` answers `Sheet::One`)?
/// The verdict the certificate reads per face; a torn face, or one
/// whose walk is unread, answers `false`.
pub fn face_describes<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: crate::FaceKey,
    band: geom_core::Band,
) -> bool {
    let Some(Ok(surface)) = body.face(face).map(|f| f.surface()) else {
        return false;
    };
    matches!(
        crate::boolean::ChartCache::default().describes(
            crate::Operand::A,
            body,
            face,
            &surface.clone(),
            band,
        ),
        Ok(crate::boolean::section_cert::Sheet::One)
    )
}
