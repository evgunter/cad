//! **An open tangent chain of mixed links fillets whole.**
//!
//! A run of an outline's lines and arcs meeting tangentially, ending at
//! a cut-off or a turn, is one open chain: a cylinder band over each
//! line and a torus band over each arc between them, consecutive bands
//! meeting G1 on the section they share at each junction, one band face
//! per link.
//!
//! The oracle is Pappus by pieces. A round of radius `r` at a square
//! edge removes, or adds, the section `A = r²(1 − π/4)`, whose centroid
//! sits `d = r(10 − 3π)/(3(4 − π))` in from both faces. A prism cut
//! square or by a mitre plane holds `A` times its centroid line's
//! length, and an arc's piece `A·θ·ρ` for a centroid at radius `ρ`; the
//! pieces abut at the junctions' section planes and at the mitre.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use crate::band_closed_mixed_chain_shapes::{assert_touch_escalation, tightest_interval};
use crate::common::interval::iv;
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Tol};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::blend::{BlendError, UnbuiltEnd, chamfer_edges, fillet_edges};
use sweep::test_support::{assert_naming_totality, at_rest, extruded};
use topo::{Body, EdgeKey, validate_geometric};

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

/// The section a round of radius `r` removes or adds, and its
/// centroid's inset from each face.
pub(crate) fn section(r: f64) -> (f64, f64) {
    (
        r * r * (1.0 - PI / 4.0),
        r * (10.0 - 3.0 * PI) / (3.0 * (4.0 - PI)),
    )
}

/// An outline of `(x, y, bulge)` vertices extruded from `z0` up `h`, at
/// any scalar.
pub(crate) fn outline<T: Decide + topo::AtRestPolicy>(
    o: &[(f64, f64, f64)],
    z0: f64,
    h: f64,
) -> Body<T> {
    let plane = SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(z0)));
    extruded(
        plane,
        vec![bulge_loop(
            o.iter()
                .map(|&(x, y, q)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(q)))
                .collect(),
        )],
        T::from_f64(h),
        tol(),
    )
}

/// The rounded corner's radius.
pub(crate) const R: f64 = 0.3;

/// **The L-plate**: an L of arms 2 and 1 wide, its outer corner at
/// `(2, 0)` rounded at `R`, `z ∈ [0, 0.5]`. The run is the top's line
/// along `y = 0`, the arc, and the line along `x = 2`, cut off square at
/// the walls `x = 0` and `y = 1`.
pub(crate) fn l_plate<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    let q = (FRAC_PI_2 / 4.0).tan();
    outline(
        &[
            (0.0, 0.0, 0.0),
            (2.0 - R, 0.0, q),
            (2.0, R, 0.0),
            (2.0, 1.0, 0.0),
            (1.0, 1.0, 0.0),
            (1.0, 2.0, 0.0),
            (0.0, 2.0, 0.0),
        ],
        0.0,
        0.5,
    )
}

/// The teardrop: two lines `√3` long from a 60° point at the origin,
/// tangent to a 240° arc of radius 1 about `(2, 0)`, `z ∈ [0, 1]`.
fn teardrop<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    let s3 = 3f64.sqrt();
    outline(
        &[(0.0, 0.0, 0.0), (1.5, -s3 / 2.0, s3), (1.5, s3 / 2.0, 0.0)],
        0.0,
        1.0,
    )
}

pub(crate) fn mid<T: Bounds>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

/// The edges of `body` whose two ends lie at height `z` and whose
/// midpoint `keep` admits.
pub(crate) fn edges_at<T: Decide + Bounds>(
    body: &Body<T>,
    z: f64,
    keep: impl Fn(f64, f64) -> bool,
) -> Vec<EdgeKey> {
    let mut all = topo::query::all_edges(body);
    all.sort_unstable();
    all.into_iter()
        .filter(|&e| {
            let (s, t) = body.edge_vertices(e).unwrap();
            let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let (a, b) = (p(s), p(t));
            (mid(a.z) - z).abs() < 1e-9
                && (mid(b.z) - z).abs() < 1e-9
                && keep(0.5 * (mid(a.x) + mid(b.x)), 0.5 * (mid(a.y) + mid(b.y)))
        })
        .collect()
}

/// A body's volume and the half-width of its certified enclosure.
pub(crate) fn volume<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
    body: &Body<T>,
) -> (f64, f64) {
    let p = topo::mass_properties(
        &topo::test_support::finished("the measured body", Body::clone(body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("certified props");
    let (lo, hi) = (p.enclosure.volume.lo(), p.enclosure.volume.hi());
    (0.5 * (lo + hi), 0.5 * (hi - lo) + p.enclosure.volume_pad)
}

/// **A slanted section's shared row at `Interval` at the tightest ε**:
/// where a junction's straight link runs off the axes, the section does
/// not stand as the shared row of its two bands at the certified scalar
/// at ε = 1e-12, before its touch is read, on a closed rim as on an open
/// one
/// (`work/band/every-mixed-rims-section-escalates-its-touch-reading-at-interval-at-eps-1e-12.md`).
/// Either the pick's reading of it as a row of both bands is undecided
/// (unbuilt), or the pick reads it and the shared row's certificate
/// reads one band's image in band, at the contact edge's description: a
/// finding, never another description put in its place.
pub(crate) fn assert_shared_row_unadmitted(what: &str, e: &BlendError) {
    let unread = matches!(e, BlendError::UnsupportedGeometry { detail, .. }
        if *detail == "a junction's section is not read as a row of both its bands at this tolerance");
    let refused = matches!(e, BlendError::Op { source, .. }
    if matches!(
        source.as_ref(),
        topo::EulerOpError::DescriptionUncertified {
            error: geom_brep::CertifyError::Row {
                refusal: geom_brep::RowRefusal::ImageEscalated { .. },
                ..
            },
            ..
        }
    ));
    assert!(
        unread || refused,
        "{what}: at Interval at ε 1e-12 a slanted section's shared row does not admit, got {e:?}"
    );
}

/// **A slanted section admitted, then its touch escalating, at `Interval`
/// at the tightest ε**: the turned L-plate's section certifies as the
/// shared row of its two bands, on its faces' stored charts, and the
/// edge's touch reading lands in band (the one contact reader's
/// [`geom_brep::contact::CONTACT_TOUCH`])
/// (`work/band/every-mixed-rims-section-escalates-its-touch-reading-at-interval-at-eps-1e-12.md`).
/// A refusal of the shared row itself, the outcome before the charts were
/// read as their frames' rotations, is a move back and fails here.
pub(crate) fn assert_shared_row_touch_unsettled(what: &str, e: &BlendError) {
    let touch = format!("predicate: Some({:?})", geom_brep::contact::CONTACT_TOUCH);
    assert!(
        format!("{e:?}").contains(&touch),
        "{what}: the shared row admits and its touch reading lands in band: {e:?}"
    );
}

/// **A chamfer's mixed chain at `Interval` at the tightest ε**: its
/// section's shared row does not admit, on axis-aligned outlines too
/// ([`assert_shared_row_unadmitted`]), or, where a junction runs off the
/// axes (the teardrop, the barrel), a contact edge's certificate
/// escalates first, its carrier's residual on a band or its rung-3
/// reading on the cone in band
/// (`work/band/every-mixed-rims-section-escalates-its-touch-reading-at-interval-at-eps-1e-12.md`).
pub(crate) fn assert_chamfer_unbuilt_at_the_tightest(what: &str, e: &BlendError) {
    // Three shapes, not one: which certificate the carve's description
    // pass reads first is the edge order's, and each is the same row's.
    let text = format!("{e:?}");
    let contact = text.contains("surgery contact edge")
        && text.contains("Indeterminate")
        && ((text.contains("SurfaceResidual")
            && text.contains("predicate: Some(\"carrier_on_surface"))
            || text.contains("AnalyticRung3(Stalled { operand: Cone"));
    if !contact {
        assert_shared_row_unadmitted(what, e);
    }
}

/// Fillet `edges` of `body` at `r` and check the carve: tier 3, naming
/// total, one band face per link and one section per junction, and the
/// volume moved (`sign` −1 removed, +1 added) at `truth`. At `Interval`
/// at ε = 1e-12 the row refuses as `tightest` says instead
/// ([`tightest_interval`]).
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_row<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
    what: &str,
    body: &Body<T>,
    edges: &[EdgeKey],
    r: f64,
    size: T,
    (links, junctions): (usize, usize),
    (sign, truth): (f64, f64),
    tightest: fn(&str, &BlendError),
) {
    let out = match fillet_edges(&at_rest(body, tol()), edges, size, tol()) {
        Ok(out) => {
            assert!(
                !tightest_interval::<T>(),
                "{what}: built where its touch escalates"
            );
            out
        }
        Err(e) if tightest_interval::<T>() => {
            tightest(what, &e.error);
            return;
        }
        Err(e) => panic!("{what}: the open mixed chain fillets whole at r = {r}, got {e:?}"),
    };
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
    assert_naming_totality(body, &out, edges, what);
    let rec = &out.naming;
    assert_eq!(rec.blends.len(), links, "{what}: one band face per link");
    assert_eq!(
        out.blend_faces.len(),
        links,
        "{what}: one blend face per link"
    );
    assert_eq!(
        rec.sections.len(),
        junctions,
        "{what}: one section per junction"
    );
    let (v0, w0) = volume(body);
    let (v1, w1) = volume(&out.body);
    assert!(
        w0 + w1 < 1e-7,
        "{what}: the enclosure is a claim: ±{}",
        w0 + w1
    );
    let moved = sign * (v1 - v0);
    assert!(
        (moved - truth).abs() <= w0 + w1 + 1e-12,
        "{what}: ΔV {moved} is Pappus's {truth} (enclosure ±{})",
        w0 + w1
    );
}

/// The L-plate's run: the two lines' prisms, `2 − R` and `1 − R` long,
/// and the quarter arc's piece at centroid radius `R − d`.
fn l_plate_row<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
    what: &str,
    r: f64,
    size: T,
) {
    let body = l_plate::<T>();
    let run = edges_at(&body, 0.5, |x, y| y.abs() < 1e-9 || (x > 1.5 && y < 0.9));
    assert_eq!(run.len(), 3, "{what}: the line, the arc and the line");
    let (a, d) = section(r);
    let truth = a * ((2.0 - R) + (1.0 - R) + FRAC_PI_2 * (R - d));
    let tightest = assert_touch_escalation;
    run_row(what, &body, &run, r, size, (3, 2), (-1.0, truth), tightest);
}

/// **The L-plate's rounded outer corner run, cut off square at both
/// ends**, removes Pappus's volume by pieces, at `f64` and near the
/// validity bound `r < R/2`.
#[test]
fn an_l_plates_rounded_corner_run_fillets_whole_removing_pappuss_volume() {
    for r in [0.1, 0.14] {
        l_plate_row::<f64>(&format!("L-plate, r = {r}"), r, r);
    }
}

/// The same run at the certified scalar.
#[test]
fn an_l_plates_rounded_corner_run_fillets_whole_at_interval() {
    for r in [0.1, 0.14] {
        l_plate_row::<Interval>(&format!("L-plate, Interval, r = {r}"), r, iv(r));
    }
}

/// The teardrop's rim: each line's centroid runs `√3 − d·cot 30°` from
/// its junction to the mitre plane, and the arc's `240°` at `1 − d`.
fn teardrop_row<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
    what: &str,
    r: f64,
    size: T,
) {
    let body = teardrop::<T>();
    let rim = edges_at(&body, 1.0, |_, _| true);
    assert_eq!(rim.len(), 3, "{what}: two lines and the arc");
    let (a, d) = section(r);
    let s3 = 3f64.sqrt();
    let truth = a * (1.0 - d) * (2.0 * s3 + 4.0 * PI / 3.0);
    let tightest = assert_shared_row_unadmitted;
    run_row(what, &body, &rim, r, size, (3, 2), (-1.0, truth), tightest);
}

/// **The teardrop's rim, which turns once, breaks at its turn into one
/// open mixed chain** whose two lines meet in the mitre, and it removes
/// Pappus's volume by pieces.
#[test]
fn a_teardrops_rim_fillets_whole_through_its_turn_removing_pappuss_volume() {
    teardrop_row::<f64>("teardrop", 0.1, 0.1);
}

/// The same rim at the certified scalar.
#[test]
fn a_teardrops_rim_fillets_whole_at_interval() {
    teardrop_row::<Interval>("teardrop, Interval", 0.1, iv(0.1));
}

/// **A notch's floor**: a `3 × 2 × 1` block less the prism over
/// `x ≥ 1, y ≤ 1` from `z = 0.5` up, its inner corner at `(1, 1)`
/// rounded at `R`. The floor's rim is the line along `x = 1`, the arc
/// and the line along `y = 1`, cut off square at the walls `y = 0` and
/// `x = 3`; a concave round there adds the section along it.
fn notch() -> Body<f64> {
    use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};
    let q = (FRAC_PI_2 / 4.0).tan();
    let block = sweep::test_support::block::<f64>(3.0, 2.0, 1.0, tol());
    let cut = outline::<f64>(
        &[
            (1.0, -1.0, 0.0),
            (4.0, -1.0, 0.0),
            (4.0, 1.0, 0.0),
            (1.0 + R, 1.0, q),
            (1.0, 1.0 - R, 0.0),
        ],
        0.5,
        1.0,
    );
    boolean_op_with(
        BooleanOp::Subtract,
        &sweep::test_support::finished("the block", block, tol()),
        &sweep::test_support::finished("the notch", cut, tol()),
        SweepStrategy::Realized,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the notch builds: {e:?}"))
    .body()
    .expect("the notch is a body")
    .body
    .clone()
    .into_body()
}

/// **A notch's floor, a concave open mixed chain**, adds Pappus's
/// volume by pieces: the lines' prisms `1 − R` and `2 − R` long and the
/// quarter arc's piece at `R − d` from the corner's axis, the fill lying
/// on the axis side of the concave wall.
#[test]
fn a_notchs_rounded_floor_run_fillets_whole_adding_pappuss_volume() {
    let body = notch();
    let floor = edges_at(&body, 0.5, |x, y| y > 1e-9 && x < 3.0 - 1e-9);
    assert_eq!(
        floor.len(),
        3,
        "the floor's rim: the line, the arc and the line"
    );
    for r in [0.1, 0.14] {
        let (a, d) = section(r);
        let truth = a * ((1.0 - R) + (2.0 - R) + FRAC_PI_2 * (R - d));
        run_row(
            &format!("notch floor, r = {r}"),
            &body,
            &floor,
            r,
            r,
            (3, 2),
            (1.0, truth),
            assert_touch_escalation,
        );
    }
}

/// **The chamfer's one row check**, for its closed rims, open runs and
/// shapes alike: chamfer `edges` of `body` at `s`, and check the carve
/// is tier 3, its naming total over `requested` (the request less any
/// smooth seam), one band face per link (`links`), a strip over each
/// line and a frustum over each arc, one section per junction
/// (`junctions`), and the signed volume change `V₁ − V₀` at `dv` within
/// the certified enclosure. At `Interval` at ε = 1e-12 a refusal is the
/// one [`assert_chamfer_unbuilt_at_the_tightest`] pins; a chain whose
/// sections admit there (the slot at 30°, since its bands' frames are
/// minted decided) is held to the same checks as at every other row.
pub(crate) fn chamfer_row<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
    what: &str,
    body: &Body<T>,
    (edges, requested): (&[EdgeKey], &[EdgeKey]),
    s: T,
    (links, junctions): (usize, usize),
    dv: f64,
) -> Option<sweep::blend::Blended<T>> {
    let out = match chamfer_edges(&at_rest(body, tol()), edges, s, tol()) {
        Ok(out) => out,
        Err(e) if tightest_interval::<T>() => {
            assert_chamfer_unbuilt_at_the_tightest(what, &e.error);
            return None;
        }
        Err(e) => panic!("{what}: the chain chamfers whole, got {e:?}"),
    };
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
    assert_naming_totality(body, &out, requested, what);
    let rec = &out.naming;
    assert_eq!(rec.blends.len(), links, "{what}: one band face per link");
    assert_eq!(
        rec.sections.len(),
        junctions,
        "{what}: one section per junction"
    );
    for &(face, link) in &rec.blends {
        let surface = out.body.face_surface(face).expect("a band face's surface");
        let arc = matches!(
            body.get_edge(link)
                .and_then(|d| body.get_curve_geom(d.curve))
                .and_then(|g| g.certified())
                .map(|c| c.carrier()),
            Some(geom::Curve3::Circle(_))
        );
        assert!(
            matches!(
                (arc, surface),
                (true, geom::Surface::Cone { .. }) | (false, geom::Surface::Plane { .. })
            ),
            "{what}: an arc's band is a frustum and a line's a strip, got {surface:?}"
        );
    }
    let (v0, w0) = volume(body);
    let (v1, w1) = volume(&out.body);
    assert!(
        w0 + w1 < 1e-7,
        "{what}: the enclosure is a claim: ±{}",
        w0 + w1
    );
    assert!(
        ((v1 - v0) - dv).abs() <= w0 + w1 + 1e-12,
        "{what}: V₁ − V₀ = {} is Pappus's {dv} (enclosure ±{})",
        v1 - v0,
        w0 + w1
    );
    Some(out)
}

/// **The open mixed chains chamfered**, each at Pappus by pieces: the
/// triangle `s²/2` along each line, cut square at a wall or by a mitre
/// plane, and an arc's piece `(s²/2)·θ·ρ̄` about the centroid at
/// `ρ̄ = R − s/3` from its axis (the host runs from each rim toward it).
/// The L-plate's run ends square at both walls; the teardrop's lines
/// meet in its 60° point's mitre, each centroid line `√3 − (s/3)·cot 30°`
/// long; the notch's floor adds what the others remove.
fn open_chamfer_rows<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(scalar: &str) {
    let tri = |s: f64| 0.5 * s * s;
    let l = l_plate::<T>();
    let run = edges_at(&l, 0.5, |x, y| y.abs() < 1e-9 || (x > 1.5 && y < 0.9));
    assert_eq!(run.len(), 3, "the L-plate's line, arc and line");
    let tear = teardrop::<T>();
    let rim = edges_at(&tear, 1.0, |_, _| true);
    assert_eq!(rim.len(), 3, "the teardrop's two lines and arc");
    let s3 = 3f64.sqrt();
    for s in [0.05, 0.14] {
        let truth = tri(s) * ((2.0 - R) + (1.0 - R) + FRAC_PI_2 * (R - s / 3.0));
        let what = format!("{scalar}: L-plate, s = {s}");
        chamfer_row(&what, &l, (&run, &run), T::from_f64(s), (3, 2), -truth);
        let truth = tri(s) * (1.0 - s / 3.0) * (2.0 * s3 + 4.0 * PI / 3.0);
        let what = format!("{scalar}: teardrop, s = {s}");
        chamfer_row(&what, &tear, (&rim, &rim), T::from_f64(s), (3, 2), -truth);
    }
}

#[test]
fn open_mixed_chains_chamfer_whole_at_pappuss_volume() {
    open_chamfer_rows::<f64>("f64");
}

#[test]
fn open_mixed_chains_chamfer_whole_at_pappuss_volume_at_interval() {
    open_chamfer_rows::<Interval>("Interval");
}

#[test]
fn a_notchs_rounded_floor_run_chamfers_whole_adding_pappuss_volume() {
    let body = notch();
    let floor = edges_at(&body, 0.5, |x, y| y > 1e-9 && x < 3.0 - 1e-9);
    assert_eq!(floor.len(), 3, "the floor's line, arc and line");
    for s in [0.05, 0.14] {
        let truth = 0.5 * s * s * ((1.0 - R) + (2.0 - R) + FRAC_PI_2 * (R - s / 3.0));
        let what = format!("notch floor, s = {s}");
        chamfer_row(&what, &body, (&floor, &floor), s, (3, 2), truth);
    }
}

/// **A torus or frustum link at an open chain's end refuses at the open
/// door**: a half-disc's arc, closed by two lines meeting below its
/// centre, requested alone ends at two sharp corners, cut off in walls
/// that do not hold its axis; even a wall that does, whose section of the
/// torus is a circle, has no built cut-off
/// (`work/band/an-end-torus-link-cut-off-in-its-meridian-plane-is-unbuilt.md`).
/// The chamfer's frustum there refuses the same, at predicate 6, which
/// asks the door before it reads a corner at either sharp end.
#[test]
fn a_torus_link_at_an_open_chains_end_refuses_at_the_open_door() {
    let body = outline::<f64>(
        &[(1.0, 0.0, 1.0), (-1.0, 0.0, 0.0), (0.0, -1.0, 0.0)],
        0.0,
        0.5,
    );
    let arc = edges_at(&body, 0.5, |x, y| x.abs() < 0.1 && y > -0.1);
    assert_eq!(arc.len(), 1, "the D's arc");
    let fillet = fillet_edges(&at_rest(&body, tol()), &arc, 0.1, tol()).map_err(|r| r.error);
    let chamfer = chamfer_edges(&at_rest(&body, tol()), &arc, 0.1, tol()).map_err(|r| r.error);
    for (what, got) in [("a torus", fillet), ("a frustum", chamfer)] {
        assert!(
            matches!(
                &got,
                Err(BlendError::UnsupportedChain { edge, detail })
                    if *edge == arc[0]
                        && detail.contains("a band of revolution between two junctions")
            ),
            "{what} at an open chain's end has no built end, got {got:?}"
        );
    }
}

/// **A smooth outline filleted in part stays refused**, at the end
/// where the request stops while its edge runs on smoothly into one it
/// does not name, whatever the arm of the link that stops there
/// (`work/band/a-smooth-outline-filleted-in-part-stops-at-a-tangent-junction.md`):
/// the rounded plate's run of line, arc and line requested alone, the
/// L-plate's line alone, line and arc, and arc alone, and a stadium's
/// line alone. The refusal names exactly the edge the run goes on into —
/// the next top edge of the outline at the refusing vertex, never the
/// vertical tangency seam beside it — and its recourse names the whole
/// smooth run. Following `edge()` one edge at a time builds the run.
#[test]
fn a_smooth_outline_filleted_in_part_refuses_naming_the_whole_run() {
    let q = (FRAC_PI_2 / 4.0).tan();
    let (hx, hy) = (1.0, 0.6);
    let (ax, ay) = (hx - R, hy - R);
    let plate = outline::<f64>(
        &[
            (-ax, -hy, 0.0),
            (ax, -hy, q),
            (hx, -ay, 0.0),
            (hx, ay, q),
            (ax, hy, 0.0),
            (-ax, hy, q),
            (-hx, ay, 0.0),
            (-hx, -ay, q),
        ],
        0.0,
        0.5,
    );
    let l = l_plate::<f64>();
    let stadium = outline::<f64>(
        &[
            (0.0, 0.0, 0.0),
            (2.0, 0.0, 1.0),
            (2.0, 1.0, 0.0),
            (0.0, 1.0, 1.0),
        ],
        0.0,
        0.5,
    );
    let rows = [
        (
            "rounded plate's run",
            &plate,
            edges_at(&plate, 0.5, |x, y| {
                y < -hy + 1e-9 || x > hx - 1e-9 || (x > 0.5 && y < -0.2)
            }),
            3,
        ),
        (
            "L-plate's line",
            &l,
            edges_at(&l, 0.5, |_, y| y.abs() < 1e-9),
            1,
        ),
        (
            "L-plate's line and arc",
            &l,
            edges_at(&l, 0.5, |x, y| {
                y.abs() < 1e-9 || (x > 1.5 && x < 1.99 && y < 0.9)
            }),
            2,
        ),
        (
            "L-plate's arc",
            &l,
            edges_at(&l, 0.5, |x, y| x > 1.5 && x < 1.99 && y > 1e-9 && y < 0.9),
            1,
        ),
        (
            "stadium's line",
            &stadium,
            edges_at(&stadium, 0.5, |_, y| y.abs() < 1e-9),
            1,
        ),
    ];
    for (what, body, run, n) in rows {
        assert_eq!(run.len(), n, "{what}: the request");
        let got = fillet_edges(&at_rest(body, tol()), &run, 0.1, tol()).map_err(|r| r.error);
        let Err(
            e @ BlendError::UnbuiltEnd(UnbuiltEnd::RunOut {
                vertex,
                unrequested,
                odd: None,
            }),
        ) = &got
        else {
            panic!("{what}: a part of a smooth outline refuses at its tangent end, got {got:?}");
        };
        // The next top edge at the refusing vertex: one of the outline's
        // own edges, not in the request, and the only such edge there.
        let top = edges_at(body, 0.5, |_, _| true);
        let next: Vec<EdgeKey> = top
            .iter()
            .copied()
            .filter(|t| !run.contains(t))
            .filter(|&t| {
                body.edge_vertices(t)
                    .is_some_and(|(a, b)| a == *vertex || b == *vertex)
            })
            .collect();
        assert_eq!(
            (next.as_slice(), e.edge()),
            ([*unrequested].as_slice(), Some(*unrequested)),
            "{what}: the refusal names exactly the edge the tangent run goes on into"
        );
        assert!(
            e.to_string().contains(sweep::blend::PARTIAL_TANGENT_RUN),
            "{what}: the refusal names the tangent run requested in part"
        );
        let shown = e.to_string();
        assert!(
            shown.contains("requesting its whole smooth run"),
            "{what}: {shown}"
        );
        // Followed: each refusal's edge, added, moves the refusal or
        // builds, until the run is whole.
        let mut request = run.clone();
        let whole = top.len();
        loop {
            match fillet_edges(&at_rest(body, tol()), &request, 0.1, tol()).map_err(|r| r.error) {
                Ok(_) => break,
                Err(e) => {
                    let Some(next) = e.edge() else {
                        panic!("{what}: following the run-out met {e:?}");
                    };
                    assert!(
                        matches!(
                            e,
                            BlendError::UnbuiltEnd(UnbuiltEnd::RunOut { odd: None, .. })
                        ) && !request.contains(&next),
                        "{what}: each step names a new edge of the run, got {e:?}"
                    );
                    request.push(next);
                    assert!(request.len() <= whole, "{what}: the run is whole by now");
                }
            }
        }
    }
}

/// **`built` is embedded in the program's poses**: as built, turned
/// about a generic axis, mirrored across a generic plane and placed a
/// hundred units out ([`door_in_every_pose`]).
pub(crate) fn embedded_in_every_pose<T>(what: &str, built: topo::AtRestBody<T>)
where
    T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy + geom_core::Certifies,
    T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
{
    for (pose, report) in door_in_every_pose(built) {
        assert!(
            matches!(report.verdict, topo::clearance::Embedding::Embedded),
            "{what}, {pose}: {:?} {:?}",
            report.verdict,
            report.receipt
        );
    }
}

/// **The door's report on `built` in the program's poses**: as built,
/// turned about a generic axis, mirrored across a generic plane and
/// placed a hundred units out, each by the finished body's own move
/// doors, every face asked at the run's band and the default budgets.
pub(crate) fn door_in_every_pose<T>(
    built: topo::AtRestBody<T>,
) -> Vec<(&'static str, topo::clearance::EmbeddingReport)>
where
    T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy + geom_core::Certifies,
    T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
{
    use geom_core::{Affine3, Vec3};
    use topo::FinishedBody;
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH};
    let rigid = |m: Affine3<f64>| geom_core::test_support::rigid(&m.map(T::from_f64), tol());
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let poses = [
        ("as built", built.clone()),
        (
            "turned about a generic axis",
            built
                .moved(
                    &rigid(Affine3::rotation_about_axis(Point3::origin(), axis, 0.7)),
                    tol(),
                )
                .expect("a turn keeps it finished"),
        ),
        (
            "mirrored",
            built
                .mirrored(
                    &topo::Reflection::across(
                        Point3::new(0.1, -0.2, 0.3).map(T::from_f64),
                        axis.map(T::from_f64),
                        tol(),
                    )
                    .expect("a mirror"),
                    tol(),
                )
                .expect("a mirror keeps it finished"),
        ),
        (
            "a hundred units off",
            built
                .moved(
                    &rigid(Affine3::translation(Vec3::new(60.0, -80.0, 0.0))),
                    tol(),
                )
                .expect("a placement keeps it finished"),
        ),
    ];
    poses
        .into_iter()
        .map(|(pose, body)| {
            let report = topo::clearance::embedded(
                &body.geometric(),
                body.faces().map(|(f, _)| f).collect(),
                geom_core::Band::linear(tol()).expect("a band"),
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                },
            );
            (pose, report)
        })
        .collect()
}

/// **The L-plate's filleted run is embedded in every pose, at both
/// scalars**: the top's rim run (a line, the arc tangent to it, a line)
/// filleted at `r = 0.1` and `0.14`, built on the grid and off it (the
/// outline scaled by `0.7` and moved by `(0.13, 1/3)`, so no stored
/// coordinate is exact), each in [`embedded_in_every_pose`]'s poses.
/// The top plane meets each line's fillet cylinder at a tangent
/// line-and-arc vertex; at `Interval` a cell there holds the cylinder's
/// part only as a strip a rounding wide along the shared line, whose
/// heading is read off its side (`topo::injective`'s `heading`).
///
/// Red if a pair at that vertex is refused in any pose
/// (`work/embed/a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving.md`):
/// at `Interval`, `r = 0.14`, as built, where the heading was the chord
/// to the strip's middle.
#[test]
fn an_l_plates_filleted_run_is_embedded_in_every_pose() {
    fn row<T>(scalar: &str, size: fn(f64) -> T)
    where
        T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy + geom_core::Certifies,
        T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
    {
        let q = (FRAC_PI_2 / 4.0).tan();
        for (grid, k, (sx, sy)) in [
            ("on the grid", 1.0, (0.0, 0.0)),
            ("off the grid", 0.7, (0.13, 1.0 / 3.0)),
        ] {
            let at = |x: f64, y: f64, b: f64| (k * x + sx, k * y + sy, b);
            let body = outline::<T>(
                &[
                    at(0.0, 0.0, 0.0),
                    at(2.0 - R, 0.0, q),
                    at(2.0, R, 0.0),
                    at(2.0, 1.0, 0.0),
                    at(1.0, 1.0, 0.0),
                    at(1.0, 2.0, 0.0),
                    at(0.0, 2.0, 0.0),
                ],
                0.0,
                0.5 * k,
            );
            let run = edges_at(&body, 0.5 * k, |x, y| {
                let (x, y) = ((x - sx) / k, (y - sy) / k);
                y.abs() < 1e-9 || (x > 1.5 && y < 0.9)
            });
            assert_eq!(run.len(), 3, "{grid}: the line, the arc and the line");
            for r in [0.1, 0.14] {
                let what = format!("the L-plate's run filleted {grid}, r = {r}, at {scalar}");
                let out = fillet_edges(&at_rest(&body, tol()), &run, size(r * k), tol())
                    .unwrap_or_else(|e| panic!("{what}: the run fillets, got {e:?}"));
                embedded_in_every_pose(
                    &what,
                    sweep::test_support::finished(&what, out.body, tol()),
                );
            }
        }
    }
    row::<f64>("f64", |r| r);
    row::<Interval>("Interval", iv);
}
