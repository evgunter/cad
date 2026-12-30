//! **Tier 3's pcurve pass on a torus wall** (C4): a strut no torus
//! holds is a refusal tier 3 and the mint name, and, a definite miss
//! of a pair the kernel built, it ends as the kernel's defect at the
//! build door and as the stored culprit's at rest, though the strut is
//! scaffolding (a declaration, which no ending reads; D3); a stored row
//! stated over
//! more of its carrier than the edge spans is refused, on a complete
//! face and a half-minted one alike; and a face bounded by a Villarceau
//! arc mints.
//!
//! The strut rows run on a quarter revolve of a profile whose one arc
//! is centred off the axis, so its wall is a minted torus, with struts
//! added to that wall:
//!
//! - an OBLIQUE circle (neither a parallel, a meridian nor a Villarceau
//!   circle), which the torus's incidence test reads off the torus
//!   (`IncidenceRead::Off`);
//! - a circle ⊥ the axis through the tube's crest, centred off the
//!   axis, which the incidence test reads on the torus while it is no
//!   circle of it: it takes the general lane (D3), its projected image,
//!   and the face mints clean;
//! - a straight line, which no torus holds (`IncidenceRead::Off`).
//!
//! Adopted from PCERT reviewer R2's probes on PR 3759.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, Pcurve, PcurveCache, PcurveCertifyError};
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use topo::construction::Construct;
use topo::construction::MevSite;
use topo::pcurves::validate_pcurves;
use topo::{Body, FaceKey, HalfEdgeKey, PcurveMintError};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A quarter revolve about Y of the region under a quarter arc of
/// radius 0.5 centred at (1, 0): its curved wall is a torus.
fn torus_quarter() -> Body<f64> {
    let bulge = (core::f64::consts::FRAC_PI_8).tan();
    revolved_about_y(
        vec![
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(1.5, 0.0), bulge),
            (Point2::new(1.0, 0.5), 0.0),
        ],
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        tol(),
    )
}

/// The minted torus wall and its outer cycle.
fn torus_wall(body: &Body<f64>) -> (FaceKey, Vec<HalfEdgeKey>) {
    body.faces()
        .find_map(|(fk, f)| {
            let Surface::Torus { .. } = *body.face_surface(fk).unwrap() else {
                return None;
            };
            let topo::LoopBoundary::Cycle { first } = body.get_loop(f.outer).unwrap().boundary
            else {
                return None;
            };
            assert!(body.pcurve(first).is_some(), "the torus wall is minted");
            Some((fk, body.loop_cycle(first).unwrap()))
        })
        .expect("the revolve has a torus wall")
}

fn start_point(body: &Body<f64>, he: HalfEdgeKey) -> Point3<f64> {
    let v = body.get_half_edge(he).unwrap().start;
    *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
}

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v * (1.0 / v.dot(v).sqrt())
}

/// A circle through `p` in a plane tilted off both the torus's
/// parallels (⊥ Y) and its meridians (∋ Y).
fn oblique_circle_through(p: Point3<f64>) -> Curve3<f64> {
    let axis = unit(Vec3::new(0.7, 1.0, 0.4));
    let helper = Vec3::unit_x();
    let u = unit(helper - axis * helper.dot(axis));
    let radius = 0.3;
    Curve3::circle(p - u * radius, axis, geom_core::Size::fixture(radius), u)
}

/// A circle ⊥ the torus's axis through `p` on its crest, centred
/// `2·K·ε` off the axis: past the centring band, while it leaves the
/// crest by only the square of that.
fn crest_circle_through(p: Point3<f64>) -> Curve3<f64> {
    let delta = 2.0 * tol().k() * tol().eps();
    let center = Point3::new(0.0, p.y, delta);
    let radius = p.distance(center);
    Curve3::circle(
        center,
        Vec3::unit_y(),
        geom_core::Size::fixture(radius),
        (p - center) * (1.0 / radius),
    )
}

fn strut(body: &mut Body<f64>, he: HalfEdgeKey, end: Point3<f64>, spec: EdgeCurveSpec<f64>) {
    body.mev(MevSite::Fan { he1: he, he2: he }, end, spec, tol())
        .unwrap();
}

fn arc_strut(body: &mut Body<f64>, he: HalfEdgeKey, carrier: Curve3<f64>, span: f64) {
    let end = carrier.eval(span);
    let spec =
        EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(carrier), 0.0, span).unwrap();
    strut(body, he, end, spec);
}

/// A straight strut from `he`'s start, 0.2 up the axis.
fn line_strut(body: &mut Body<f64>, he: HalfEdgeKey) {
    let p = start_point(body, he);
    let end = p + Vec3::new(0.05, 0.2, 0.05);
    strut(body, he, end, EdgeCurveSpec::line_between(p, end));
}

/// Whether the mint's incidence read shows the carrier decidedly off its
/// chart, by a margin read past the band (`geom_brep::IncidenceRead`).
fn off_by_a_margin(e: &PcurveMintError) -> bool {
    matches!(
        e,
        PcurveMintError::Certify { error, .. }
            if matches!(geom_brep::IncidenceRead::of(error), Some(geom_brep::IncidenceRead::Off(Some(_))))
    )
}

/// A strut off the torus: its refusal is the kernel's defect at the build
/// door and the stored culprit's at rest, declared scaffold though it is.
fn off_chart(e: &PcurveMintError) -> bool {
    off_by_a_margin(e)
        && e.render(geom_brep::recourse::Reading::Build)
            .ends_with(geom_core::KERNEL_DEFECT_ENDING)
        && topo::ValidationError::Pcurve { finding: e.clone() }
            .render(geom_brep::recourse::Reading::AtRest)
            .ends_with(geom_core::KERNEL_OR_FILE_DEFECT_ENDING)
}

/// Tier 3's findings and the wall's mint, with the oblique strut at
/// cycle position `g` and the off-chart strut at `o` (`None` leaves
/// that strut out), and the body.
fn verdicts(
    g: Option<usize>,
    o: Option<usize>,
) -> (
    Vec<PcurveMintError>,
    Result<usize, PcurveMintError>,
    Body<f64>,
) {
    let mut body = torus_quarter();
    let (wall, cycle) = torus_wall(&body);
    if let Some(i) = g {
        let p = start_point(&body, cycle[i]);
        arc_strut(&mut body, cycle[i], oblique_circle_through(p), 0.2);
    }
    if let Some(i) = o {
        line_strut(&mut body, cycle[i]);
    }
    let findings = validate_pcurves(&body, band());
    let mut minted = body.clone();
    let mint = topo::mint_pcurves_of(&mut minted, &[wall], tol());
    (findings, mint, body)
}

/// **Each strut alone is read by its own class**, at whichever corner
/// it stands: the oblique circle and the line are off the torus, so tier
/// 3 names the strut and the mint refuses with it, none excused; the
/// crest circle, on it but none of its circles, takes the general lane:
/// tier 3 reads the face clean and the mint stores its projected row.
#[test]
fn each_strut_alone_is_read_by_its_own_class() {
    for i in 0..2 {
        let (f, m, _) = verdicts(Some(i), None);
        assert!(
            matches!(f.as_slice(), [e] if off_chart(e)),
            "oblique at {i}: {f:?}"
        );
        assert!(
            matches!(&m, Err(e) if off_chart(e)),
            "oblique at {i}: {m:?}"
        );
        let (f, m, _) = verdicts(None, Some(i));
        assert!(
            matches!(f.as_slice(), [e] if off_chart(e)),
            "line at {i}: {f:?}"
        );
        assert!(matches!(&m, Err(e) if off_chart(e)), "line at {i}: {m:?}");
    }
    let mut body = torus_quarter();
    let (wall, cycle) = torus_wall(&body);
    let crest = cycle
        .iter()
        .copied()
        .find(|&he| (start_point(&body, he).y - 0.5).abs() < 1e-12)
        .expect("the wall has a corner on the tube's crest");
    let p = start_point(&body, crest);
    arc_strut(&mut body, crest, crest_circle_through(p), 0.2);
    let f = validate_pcurves(&body, band());
    assert!(f.is_empty(), "crest circle: {f:?}");
    let m = topo::mint_pcurves_of(&mut body, &[wall], tol());
    assert!(m.is_ok(), "crest circle: {m:?}");
    assert!(
        body.half_edges().any(|(he, _)| body
            .pcurve(he)
            .is_some_and(|row| matches!(row.pcurve(), Pcurve::Projected(_)))),
        "crest circle: the strut's row is its projected image"
    );
}

/// **A stale wide row is refused, complete or half-minted.** On a
/// minted cylinder wall, one row is re-certified over 0.4 rad more of
/// its carrier than the edge spans (a row from before a split, say), at
/// either end, with the face left complete or a different half-edge's
/// row detached: at every choice of the end and the gap, tier 3 refuses
/// the wide row `RowInterval` — its interval is not its edge's.
#[test]
fn a_stale_wide_row_is_refused_complete_or_half_minted() {
    let base =
        crate::common::operands::n_arc_boss::<f64>(geom_core::Point2::new(0.0, 0.0), 3, 0.0, 1.0);
    let (wall, cycle) = base
        .faces()
        .find_map(|(fk, f)| {
            if !matches!(base.face_surface(fk).unwrap(), Surface::Cylinder { .. }) {
                return None;
            }
            let topo::LoopBoundary::Cycle { first } = base.get_loop(f.outer).unwrap().boundary
            else {
                return None;
            };
            Some((fk, base.loop_cycle(first).unwrap()))
        })
        .expect("the boss has a cylinder wall");
    let surface = base.face_surface(wall).unwrap().clone();
    let mut cases = 0;
    for (i, &h1) in cycle.iter().enumerate() {
        let edge = base.get_edge(base.get_half_edge(h1).unwrap().edge).unwrap();
        let carrier = base
            .get_curve_geom(edge.curve)
            .unwrap()
            .certified()
            .unwrap()
            .carrier()
            .clone();
        if !matches!(carrier, Curve3::Circle(..)) {
            continue;
        }
        let cache = base.pcurve(h1).unwrap().clone();
        let (t0, t1) = cache.params();
        for (lo, hi) in [(t0, t1 + 0.4), (t0 - 0.4, t1)] {
            for (j, &h2) in cycle.iter().enumerate() {
                let mut body = base.clone();
                let wide = cache.pcurve().clone();
                let row = PcurveCache::certify(wide, lo, hi, &carrier, &surface, band())
                    .expect("the carrier's own image certifies over a longer span");
                body.attach_pcurve(h1, row);
                if j != i {
                    body.detach_pcurve(h2);
                }
                let f = validate_pcurves(&body, band());
                assert!(
                    f.contains(&PcurveMintError::RowInterval { half_edge: h1 }),
                    "row {i} wide over [{lo}, {hi}], gap {j} (none where {j} = {i}): {f:?}"
                );
                cases += 1;
            }
        }
    }
    assert!(
        cases >= 8,
        "the boss wall has arc rows to widen: {cases} cases"
    );
}

/// A parallel of the torus through `p`, its axis tilted `tilt` off the
/// torus's own.
fn tilted_parallel_through(p: Point3<f64>, tilt: f64) -> Curve3<f64> {
    let r = (p.x * p.x + p.z * p.z).sqrt();
    Curve3::circle(
        Point3::new(0.0, p.y, 0.0),
        unit(Vec3::new(tilt, 1.0, 0.0)),
        geom_core::Size::fixture(r),
        Vec3::new(p.x / r, 0.0, p.z / r),
    )
}

/// Whether the mint refused as an escalation of `want`: the incidence
/// read in band, or a closed-form envelope term.
fn certificate_refused(e: &PcurveMintError, want: fn(&PcurveCertifyError) -> bool) -> bool {
    matches!(e, PcurveMintError::Certify { error, .. } if want(error))
}

/// How far the arc of `carrier` over `[0, span]` stands off the torus of
/// [`torus_quarter`], of radii 1 and 0.5 about `y`: read at points along it.
fn off_the_torus(carrier: &Curve3<f64>, span: f64) -> f64 {
    let at = |i: u32| carrier.eval(span * f64::from(i) / 256.0);
    let off = |p: Point3<f64>| ((p.x.hypot(p.z) - 1.0).hypot(p.y) - 0.5).abs();
    (0..=256).map(|i| off(at(i))).fold(0.0, f64::max)
}

/// **A parallel's strut tilted off the torus's axis is read by its own arc**,
/// 0.2 of the circle's turn from the corner. At the corner where the tilt
/// moves the circle along the tube it stays on the torus. At the one on the
/// tube's crest the circle leaves it by the tilt, and the arc by a fifth of
/// that. Where the arc is within `ε` and the circle is not shown to be the
/// parallel, it takes the general lane: tier 3 reads it clean and the mint
/// stores its projected row. Past `ε` along the arc its incidence read lands
/// in band (`IncidenceRead::Undecided`), and tilted by `ε` alone it is read as
/// the parallel, whose closed-form image only its certificate refuses (an
/// `EnvelopeTerm`). Tier 3 names either refusal and the mint refuses with it.
/// The reversed body reads the same throughout.
#[test]
fn a_tilted_parallel_strut_is_read_by_its_own_arc() {
    let (f, _, _) = verdicts(None, None);
    assert!(f.is_empty(), "the bare wall is clean: {f:?}");
    let eps = tol().eps();
    let incidence: fn(&PcurveCertifyError) -> bool = |e| {
        matches!(
            geom_brep::IncidenceRead::of(e),
            Some(geom_brep::IncidenceRead::Undecided(_))
        )
    };
    let envelope: fn(&PcurveCertifyError) -> bool = |e| {
        matches!(
            e,
            PcurveCertifyError::Escalated {
                check: geom_brep::PcurveCheck::EnvelopeTerm(_),
                ..
            }
        )
    };
    let span = 0.2;
    for (c, k, refusal) in [
        (0, 2.0, None),
        (1, 2.0, None),
        (1, 8.0, Some(incidence)),
        (1, 1.0, Some(envelope)),
    ] {
        let what = format!("parallel tilted {k} ε at {c}");
        let mut body = torus_quarter();
        let (wall, cycle) = torus_wall(&body);
        let p = start_point(&body, cycle[c]);
        let carrier = tilted_parallel_through(p, k * eps);
        let off = off_the_torus(&carrier, span);
        assert_eq!(off <= eps, k < 8.0, "{what}: its arc is {off} off");
        arc_strut(&mut body, cycle[c], carrier, span);
        let f = validate_pcurves(&body, band());
        let fr = validate_pcurves(&body.revert().unwrap(), band());
        let mut minted = body.clone();
        let m = topo::mint_pcurves_of(&mut minted, &[wall], tol());
        let Some(want) = refusal else {
            assert!(
                f.is_empty() && fr.is_empty() && m.is_ok(),
                "{what}: the general lane mints clean: {f:?} / {fr:?} / {m:?}"
            );
            assert!(
                minted.half_edges().any(|(he, _)| minted
                    .pcurve(he)
                    .is_some_and(|row| matches!(row.pcurve(), Pcurve::Projected(_)))),
                "{what}: the strut's row is its projected image"
            );
            continue;
        };
        assert!(
            matches!(f.as_slice(), [e] if certificate_refused(e, want)),
            "{what}: tier 3 names the refusal: {f:?}"
        );
        assert!(
            matches!(&m, Err(e) if certificate_refused(e, want)),
            "{what}: the mint refuses with it: {m:?}"
        );
        assert!(
            matches!(fr.as_slice(), [e] if certificate_refused(e, want)),
            "{what}: reversed, the same verdict: {fr:?}"
        );
    }
}

/// Whether certification refused a row as a lifted copy: its whole
/// period read as its azimuth's offset (C4: a row is its placed image).
fn is_a_lifted_copy(row: &Result<PcurveCache<f64>, geom_brep::PcurveCertifyError>) -> bool {
    matches!(
        row,
        Err(geom_brep::PcurveCertifyError::ResidualExceeded {
            check: geom_brep::PcurveCheck::EnvelopeTerm(geom_brep::EnvelopeTerm::FidelityU),
            ..
        })
    )
}

/// **A single row restated a whole period over is refused.** On the
/// minted cylinder wall of a three-arc boss, each arc row is restated
/// one period over, its interval shifted with its image, so its ends
/// still evaluate to its edge's vertices. It is a lifted copy of the
/// row, not its placed image, so certification refuses it at check 4,
/// the whole period read as the azimuth's offset (C4), and it is never
/// stored for the loop's continuity to see.
///
/// Adopted from the PCERT delta reviewer's probe on PR 3759.
#[test]
fn a_row_restated_a_whole_period_over_is_no_row() {
    let base =
        crate::common::operands::n_arc_boss::<f64>(geom_core::Point2::new(0.0, 0.0), 3, 0.0, 1.0);
    let (wall, cycle) = base
        .faces()
        .find_map(|(fk, f)| {
            if !matches!(base.face_surface(fk).unwrap(), Surface::Cylinder { .. }) {
                return None;
            }
            let topo::LoopBoundary::Cycle { first } = base.get_loop(f.outer).unwrap().boundary
            else {
                return None;
            };
            Some((fk, base.loop_cycle(first).unwrap()))
        })
        .expect("the boss has a cylinder wall");
    let surface = base.face_surface(wall).unwrap().clone();
    let tau = core::f64::consts::TAU;
    let mut cases = 0;
    for (i, &h1) in cycle.iter().enumerate() {
        let edge = base.get_edge(base.get_half_edge(h1).unwrap().edge).unwrap();
        let carrier = base
            .get_curve_geom(edge.curve)
            .unwrap()
            .certified()
            .unwrap()
            .carrier()
            .clone();
        if !matches!(carrier, Curve3::Circle(..)) {
            continue;
        }
        let cache = base.pcurve(h1).unwrap().clone();
        let (t0, t1) = cache.params();
        for shift in [tau, -tau] {
            let (lo, hi) = (t0 + shift, t1 + shift);
            let image = cache.pcurve().clone();
            let row = PcurveCache::certify(image, lo, hi, &carrier, &surface, band());
            assert!(
                is_a_lifted_copy(&row),
                "row {i} shifted {shift}: a lifted copy is no row: {row:?}"
            );
            cases += 1;
        }
    }
    // The first wall's two rims, each shifted either way.
    assert_eq!(
        cases, 4,
        "the boss wall has arc rows to shift: {cases} cases"
    );
}

/// **A loop moved a whole period over is no rows.** Every row of the
/// boss wall's loop restated one period over, consistently, is a lifted
/// copy of its row: certification refuses each one at check 4 (C4: a row
/// is its placed image), so no such loop is stored.
///
/// Adopted from the PCERT delta reviewer's round-2 probe on PR 3759.
#[test]
fn a_loop_moved_a_period_over_is_no_rows() {
    let base =
        crate::common::operands::n_arc_boss::<f64>(geom_core::Point2::new(0.0, 0.0), 3, 0.0, 1.0);
    let (wall, cycle) = base
        .faces()
        .find_map(|(fk, f)| {
            if !matches!(base.face_surface(fk).unwrap(), Surface::Cylinder { .. }) {
                return None;
            }
            let topo::LoopBoundary::Cycle { first } = base.get_loop(f.outer).unwrap().boundary
            else {
                return None;
            };
            Some((fk, base.loop_cycle(first).unwrap()))
        })
        .expect("the boss has a cylinder wall");
    let surface = base.face_surface(wall).unwrap().clone();
    let tau = core::f64::consts::TAU;
    for shift in [tau, -tau] {
        for &he in &cycle {
            let cache = base.pcurve(he).unwrap();
            let image = cache
                .pcurve()
                .translate(shift, 0.0)
                .expect("a closed form takes the map");
            let edge = base.get_edge(base.get_half_edge(he).unwrap().edge).unwrap();
            let carrier = base
                .get_curve_geom(edge.curve)
                .unwrap()
                .certified()
                .unwrap()
                .carrier()
                .clone();
            let (t0, t1) = cache.params();
            let row = PcurveCache::certify(image, t0, t1, &carrier, &surface, band());
            assert!(
                is_a_lifted_copy(&row),
                "{he:?} moved {shift}: a lifted copy is no row: {row:?}"
            );
        }
    }
}

/// The vertex of `face`'s outer cycle at `p`.
fn half_edge_at(body: &Body<f64>, face: FaceKey, p: Point3<f64>) -> HalfEdgeKey {
    let topo::LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(face).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("the face's outer loop is a cycle")
    };
    body.loop_cycle(first)
        .unwrap()
        .into_iter()
        .find(|&he| start_point(body, he).distance(p) < 1e-9)
        .unwrap_or_else(|| panic!("no vertex of the face at {p:?}"))
}

/// **A torus face bounded by a Villarceau arc mints, on either
/// family.** A half revolve (azimuth `0 → π`) of the circle of radius
/// `r` about `(R, 0)` has two torus faces, the upper and lower halves,
/// each with corners on the outer equator at azimuths `0` and `π` and
/// on the inner equator at the same two. The Villarceau circle centred
/// `r` along `+x` meets the equator at `(R + r, 0, 0)`, the outer corner
/// at `0`, and half a turn later at `(−(R − r), 0, 0)`, the inner corner
/// at `π`; between them it crosses the upper half on one family and
/// the lower on the other. `mef` joins the two corners with that arc,
/// described in the torus's chart (`EdgeDescription::Chart`), and mints
/// the split face's rows: each half of the arc is a `FocalSection` row,
/// each of the two faces' loops closes, and tier 3 reads the body
/// clean.
#[test]
fn a_torus_face_bounded_by_a_villarceau_arc_mints_on_either_family() {
    let (big, r) = (2.0_f64, 0.5_f64);
    for family in [1.0_f64, -1.0] {
        let mut body = revolved_about_y(
            vec![
                (Point2::new(big + r, 0.0), 1.0),
                (Point2::new(big - r, 0.0), 1.0),
            ],
            Revolution::Partial(core::f64::consts::PI),
            tol(),
        );
        // Which way the revolve sweeps: the side its outer equator
        // crosses at azimuth π/2.
        let sweep = body
            .edges()
            .find_map(|(_, e)| {
                let m = body
                    .get_curve_geom(e.curve)
                    .unwrap()
                    .certified()
                    .unwrap()
                    .mid_point();
                (m.y.abs() < 1e-9 && (m.z.abs() - (big + r)).abs() < 1e-9).then_some(m.z.signum())
            })
            .expect("the outer equator crosses azimuth π/2");
        let (outer, inner) = (
            Point3::new(big + r, 0.0, 0.0),
            Point3::new(-(big - r), 0.0, 0.0),
        );
        // The upper (lower) half: the torus face one of whose edges
        // passes over (under) the equator.
        let face = body
            .faces()
            .find_map(|(fk, f)| {
                let Surface::Torus { .. } = *body.face_surface(fk).unwrap() else {
                    return None;
                };
                let topo::LoopBoundary::Cycle { first } = body.get_loop(f.outer).unwrap().boundary
                else {
                    return None;
                };
                body.loop_cycle(first)
                    .unwrap()
                    .into_iter()
                    .any(|he| {
                        let e = body.get_half_edge(he).unwrap().edge;
                        let curve = body.get_edge(e).unwrap().curve;
                        let m = body
                            .get_curve_geom(curve)
                            .unwrap()
                            .certified()
                            .unwrap()
                            .mid_point();
                        m.y * family > 0.5 * r
                    })
                    .then_some(fk)
            })
            .expect("the half revolve has both torus halves");
        let chart = body.get_face(face).unwrap().surface;
        let tilt = (r / big).asin();
        let side = Vec3::new(0.0, family * tilt.sin(), sweep * tilt.cos());
        let villarceau = Curve3::circle(
            Point3::new(r, 0.0, 0.0),
            Vec3::unit_x().cross(side),
            geom_core::Size::fixture(big),
            Vec3::unit_x(),
        );
        assert!(villarceau.eval(0.0).distance(outer) < 1e-12);
        assert!(villarceau.eval(core::f64::consts::PI).distance(inner) < 1e-12);
        let spec = EdgeCurveSpec::arc_of_circle(
            geom_brep::StatedCurve::new(villarceau),
            0.0,
            core::f64::consts::PI,
        )
        .unwrap()
        .at_rest_in_chart(chart, false);
        let he1 = half_edge_at(&body, face, outer);
        let he2 = half_edge_at(&body, face, inner);
        let made = body
            .mef(
                topo::construction::MefSite::Chords { he1, he2 },
                spec,
                topo::construction::FaceSurface::Inherit,
                tol(),
            )
            .unwrap_or_else(|e| {
                panic!(
                    "family {family}: the Villarceau split refuses: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            });
        for he in [made.he_plus, made.he_minus] {
            let row = body
                .pcurve(he)
                .unwrap_or_else(|| panic!("family {family}: {he:?} has no row"));
            assert!(
                matches!(row.pcurve(), Pcurve::FocalSection(_)),
                "family {family}: the arc's row is its focal section: {:?}",
                row.pcurve()
            );
        }
        let findings = validate_pcurves(&body, band());
        assert!(
            findings.is_empty(),
            "family {family}: tier 3 reads the split clean: {findings:?}"
        );
    }
}

/// The planar cap of [`torus_quarter`] in the profile plane `z = 0`.
fn profile_cap(body: &Body<f64>) -> geom_brep::SurfaceKey {
    body.faces()
        .map(|(_, f)| f.surface)
        .find(|&k| {
            matches!(body.get_surface(k), Ok(Surface::Plane { frame, .. })
                if frame.axis().z.abs() > 0.5)
        })
        .expect("the quarter revolve has a cap in the profile plane")
}

/// A straight strut on the torus wall from a corner in the profile plane,
/// lying in that plane: DECLARED (a scaffold), or DERIVED
/// (described as a chart image of the profile cap, which it lies on, so
/// its edge certifies while its row on the torus wall cannot).
fn in_plane_strut(declared: bool) -> (Body<f64>, FaceKey) {
    let mut body = torus_quarter();
    let (wall, cycle) = torus_wall(&body);
    let he = cycle
        .iter()
        .copied()
        .find(|&he| {
            let p = start_point(&body, he);
            p.z.abs() < 1e-12 && p.x > 1.2
        })
        .expect("a wall corner in the profile plane, off the axis");
    let p = start_point(&body, he);
    let end = p + Vec3::new(0.05, 0.2, 0.0);
    let spec = if declared {
        EdgeCurveSpec::line_between(p, end)
    } else {
        let len = p.distance(end);
        EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::chart(profile_cap(&body)),
            carrier: geom_brep::StatedCurve::new(Curve3::line(
                p,
                geom::stated_direction((end - p) * (1.0 / len)),
            )),
            param_start: 0.0,
            param_end: len,
        }
    };
    strut(&mut body, he, end, spec);
    (body, wall)
}

/// **A strut off its face ends by the door, whoever placed it** (D3, D4
/// ¶1 (iv)): the one map (`geom_brep::IncidenceRead::ending`) the build
/// Display and the at-rest reason read alike. The same line strut on the
/// torus wall, declared (a scaffold) and derived (a chart image of the
/// profile cap it lies on), definitely off the wall:
///
/// - at the build door (`topo::mint_pcurves_of`), the kernel's defect;
/// - at rest (tier 3's finding), the stored culprit's;
/// - declared and derived alike, word for word.
///
/// A kernel build's miss read as a lever reds the build row.
#[test]
fn a_strut_off_its_face_ends_by_the_door_whoever_placed_it() {
    let mut texts = Vec::new();
    for declared in [true, false] {
        let (mut body, wall) = in_plane_strut(declared);
        let findings = validate_pcurves(&body, band());
        let [finding] = findings.as_slice() else {
            panic!("declared {declared}: {findings:?}")
        };
        assert!(off_by_a_margin(finding), "declared {declared}: {finding:?}");
        let minted = topo::mint_pcurves_of(&mut body, &[wall], tol()).unwrap_err();
        assert_eq!(&minted, finding, "the mint and tier 3 refuse alike");
        let built = minted.render(geom_brep::recourse::Reading::Build);
        let at_rest = topo::ValidationError::Pcurve { finding: minted }
            .render(geom_brep::recourse::Reading::AtRest);
        for (door, text, culprit) in [
            ("build", &built, geom_core::KERNEL_DEFECT_ENDING),
            ("rest", &at_rest, geom_core::KERNEL_OR_FILE_DEFECT_ENDING),
        ] {
            assert!(
                text.ends_with(culprit),
                "declared {declared} at {door}: {text}"
            );
            assert!(
                !text.contains("Recourse"),
                "declared {declared} at {door}: {text}"
            );
        }
        texts.push([built, at_rest].map(|t| unquoted(&t)));
    }
    assert_eq!(texts[0], texts[1], "who placed the strut moves no ending");
}

/// `text` without the margin its read quotes: the two placements read
/// the one miss from coordinates rounded at their own reach, so the
/// quoted number may differ in its last place while the words may not.
fn unquoted(text: &str) -> String {
    match text.find(" (margin ") {
        Some(at) => {
            let close = at + text[at..].find(')').expect("the quote closes");
            format!("{}{}", &text[..at], &text[close + 1..])
        }
        None => text.to_owned(),
    }
}

/// An extruded half-moon, an arc of 1 m about the origin over `(-half, half)`
/// and its chord, its top then leaned about the level line square to `along`
/// until the arc stands `far` over it and as far under.
fn half_moon_with_its_top_leaned(
    half: f64,
    along: Vec3<f64>,
    far: f64,
) -> Result<Body<f64>, topo::EulerOpError> {
    use topo::construction::{Rechart, Redescription};
    let (sin, cos) = half.sin_cos();
    let mut body = sweep::test_support::extruded(
        profile::SketchPlane::xy_at(Point3::origin()),
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(cos, -sin), (0.5 * half).tan()),
            (Point2::new(cos, sin), 0.0),
        ])],
        0.5,
        tol(),
    );
    let (top, sense, frame) = body
        .faces()
        .find_map(|(key, face)| match *body.face_surface(key).unwrap() {
            Surface::Plane { frame } if frame.origin().z > 0.25 && frame.axis().z > 0.9 => {
                Some((key, face.sense, frame))
            }
            _ => None,
        })
        .expect("the half-moon has a top");
    let reach = |k: u32| {
        let (s, c) = (half * (f64::from(k) / 1024.0 - 1.0)).sin_cos();
        c * along.x + s * along.y
    };
    let (lo, hi) = (0..=2048)
        .map(reach)
        .fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
    let lean = 2.0 * far / (hi - lo);
    let (mid, up) = (0.5 * (lo + hi), Vec3::unit_z());
    let unit = |v: Vec3<f64>| v * (1.0 / v.norm());
    let leaned = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(mid * along.x, mid * along.y, frame.origin().z),
            unit(up - along * lean),
            unit(along + up * lean),
        ),
    };
    let charts = vec![Rechart::new(leaned, top, sense)];
    let carried = Redescription::keeping_curves(body.carried_redescriptions(&charts).unwrap());
    body.set_face_surfaces_describing(charts, &carried, tol())?;
    Ok(body)
}

/// **A flat face's arc is read at rest to `ε`, however long it is**: a body
/// whose top stands off its rim's arc by less than `ε` is valid. No door makes
/// one that stands off by more: the arc's own certificate refuses the plane.
#[test]
fn a_flat_faces_arc_is_on_it_up_to_eps_at_rest() {
    for half in [0.1, 0.3, 0.7, 1.2] {
        for along in (0..6).map(|k| 0.5 * f64::from(k)) {
            let along = Vec3::new(along.cos(), along.sin(), 0.0);
            for k in [0.5, 0.8, 0.95, 0.99, 1.05, 3.0] {
                let what = format!("half {half}, leaned along {along:?}, {k} ε off");
                match half_moon_with_its_top_leaned(half, along, k * tol().eps()) {
                    Ok(body) => {
                        let read = topo::validate::validate_geometric(&body, tol());
                        assert!(k < 1.0 && read.is_ok(), "{what}: {:?}", read.err());
                    }
                    Err(refused) => assert!(
                        k > 1.0
                            && matches!(refused, topo::EulerOpError::DescriptionUncertified { .. }),
                        "{what}: {refused:?}"
                    ),
                }
            }
        }
    }
}
