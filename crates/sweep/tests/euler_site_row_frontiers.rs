//! **The two frontiers of an Euler operator's mint-site rows**, on the
//! charts only a sweep builds: a DESCRIBED-NURBS wall and a CONE.
//!
//! An Euler operator that adds a half-edge to a face whose pcurve rows
//! are complete mints that half-edge's row before it returns, under its
//! own `Decide` bound, through the closed-form derivation the analytic
//! charts share (`topo::pcurves`' `site_rows`; the cylinder rows are
//! `topo`'s `euler_site_pcurve_rows`). Two places sit outside that:
//!
//! - a SPLINE chart, whose images derive from the edge's description
//!   through the fitted lane, which the operators do not carry — the op
//!   refuses there, typed, with the body untouched;
//! - a carrier outside an analytic chart's closed-form classes, where
//!   the op stores nothing on the face — and the minting pass, which
//!   leaves a face uncovered only for a carrier that can lie on it,
//!   refuses one that cannot, as does tier 3 on the body left at rest.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, Pcurve};
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{revolved_about_y, stacked_at};
use topo::construction::Construct;
use topo::construction::MevSite;
use topo::pcurves::{SiteRowRefusal, validate_pcurves};
use topo::{Body, EulerOpError, FaceKey, HalfEdgeKey, PcurveMintError};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The first face of `body` on a chart `pick` accepts that stores a
/// row, with the first half-edge of its outer loop.
fn minted_face(body: &Body<f64>, pick: impl Fn(&Surface<f64>) -> bool) -> (FaceKey, HalfEdgeKey) {
    body.faces()
        .find_map(|(fk, f)| {
            if !pick(body.face_surface(fk).unwrap()) {
                return None;
            }
            let topo::LoopBoundary::Cycle { first } = body.get_loop(f.outer).unwrap().boundary
            else {
                return None;
            };
            body.pcurve(first).is_some().then_some((fk, first))
        })
        .expect("the fixture has a minted face on that chart")
}

/// A lofted square prism, whose walls are minted DESCRIBED-NURBS charts.
fn lofted_prism() -> Body<f64> {
    let v = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let sq = || {
        vec![bulge_loop(vec![
            v(0.0, 0.0),
            v(2.0, 0.0),
            v(2.0, 2.0),
            v(0.0, 2.0),
        ])]
    };
    sweep::loft_body::<f64>(
        &[sq(), sq()],
        &stacked_at(&[0.0, 1.0]),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .expect("the prism builds")
    .body
    .into_body()
}

fn start_point(body: &Body<f64>, he: HalfEdgeKey) -> Point3<f64> {
    let v = body.get_half_edge(he).unwrap().start;
    *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
}

/// **The fitted frontier.** A strut on a lofted prism's wall — a
/// described-NURBS chart, minted by the loft — refuses
/// `SiteRowRefusal::SplineChart`, naming the wall, and leaves the body
/// exactly as it was. Before this refusal existed the op returned `Ok`
/// with the wall half-minted.
#[test]
fn a_strut_on_a_minted_spline_wall_refuses_with_the_body_untouched() {
    let mut body = lofted_prism();
    let (wall, he) = minted_face(&body, |s| s.spline_chart().is_some());
    let before = format!("{body:?}");
    let refused = body
        .mev_line(
            MevSite::Fan { he1: he, he2: he },
            start_point(&body, he) + Vec3::new(0.0, 0.0, 0.25),
            tol(),
        )
        .unwrap_err();
    assert_eq!(
        refused,
        EulerOpError::PcurveMint {
            face: wall,
            refusal: SiteRowRefusal::SplineChart
        }
    );
    assert_eq!(format!("{body:?}"), before);
}

/// **An off-chart strut leaves the wall unminted, and tier 3 and the
/// pass both name it.** A quarter revolve of a trapezoid mints a cone
/// wall. A strut from one of its corners along a circle tilted off the
/// cone's axis is outside the cone chart's closed-form classes (rims
/// and rulings): the op, mid-surgery, returns `Ok` with no row on the
/// wall. A circle whose plane is not ⊥ the axis is no plane section of
/// a right circular cone, so the strut does not lie on its face; read
/// at rest before the finish completes it, the wall reads loud at tier
/// 3, which re-derives a rowless face and reports why it stores nothing, and the
/// minting pass, re-run, refuses it the same way. The strut and the
/// wall are both the kernel's, so the build door ends the miss as the
/// kernel's defect and tier 3 as the stored culprit's, though the strut
/// is scaffolding (a declaration, which no ending reads; D3).
#[test]
fn a_tilted_circle_strut_on_a_minted_cone_leaves_the_wall_unminted() {
    let v = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let mut body = revolved_about_y(
        vec![v(1.0, 0.0), v(2.0, 0.0), v(1.5, 1.0), v(1.0, 1.0)],
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        tol(),
    );
    let (cone, he) = minted_face(&body, |s| matches!(s, Surface::Cone { .. }));
    // The revolve axis is the sketch's y-axis, world `Y`: a circle in a
    // plane normal to world `X` is not a rim of this cone.
    let p = start_point(&body, he);
    let (r, theta) = (0.1, 0.5);
    let carrier = Curve3::circle(
        p - Vec3::unit_y() * r,
        Vec3::unit_x(),
        geom_core::Size::fixture(r),
        Vec3::unit_y(),
    );
    let end = carrier.eval(theta);
    let spec =
        EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(carrier), 0.0, theta).unwrap();
    let made = body
        .mev(MevSite::Fan { he1: he, he2: he }, end, spec, tol())
        .unwrap();
    let f = body.get_face(cone).unwrap();
    let topo::LoopBoundary::Cycle { first } = body.get_loop(f.outer).unwrap().boundary else {
        panic!("the cone wall is bounded by a cycle")
    };
    let cycle = body.loop_cycle(first).unwrap();
    assert!(cycle.contains(&made.he_plus));
    assert!(
        cycle.iter().all(|&he| body.pcurve(he).is_none()),
        "the cone wall kept a row the minting pass would not store"
    );
    let off_chart = |e: &topo::PcurveMintError| {
        matches!(
            *e,
            topo::PcurveMintError::Certify {
                half_edge,
                ref error,
                ..
            } if (half_edge == made.he_plus || half_edge == made.he_minus)
                && matches!(
                    geom_brep::IncidenceRead::of(error),
                    Some(geom_brep::IncidenceRead::Off(_))
                )
        )
    };
    let findings = validate_pcurves(&body, band());
    assert!(
        matches!(findings.as_slice(), [f] if off_chart(f)),
        "tier 3 names the strut off the rowless cone wall: {findings:?}"
    );
    let refused = topo::mint_pcurves_of(&mut body, &[cone], tol()).unwrap_err();
    assert!(
        off_chart(&refused),
        "the strut is not on the cone: {refused:?}"
    );
    assert_eq!(
        findings,
        vec![refused.clone()],
        "tier 3 reads the mint's own refusal"
    );
    assert!(cycle.iter().all(|&he| body.pcurve(he).is_none()));
    let built = refused.render(geom_brep::recourse::Reading::Build);
    let at_rest = topo::ValidationError::Pcurve { finding: refused }
        .render(geom_brep::recourse::Reading::AtRest);
    assert!(built.ends_with(geom_core::KERNEL_DEFECT_ENDING), "{built}");
    assert!(
        at_rest.ends_with(geom_core::KERNEL_OR_FILE_DEFECT_ENDING),
        "{at_rest}"
    );
}

/// **The fitted frontier refuses last.** On the lofted prism's minted
/// wall, a `mef` whose chord misses its far end fails two gates: the
/// geometry gate (the curve does not certify) and the mint-site gate
/// (the wall is a spline chart). The operator's precondition order puts
/// the mint-site refusal after every other check, so the refusal names
/// the certification, and the body is untouched.
#[test]
fn a_chord_that_fails_certification_on_a_spline_wall_names_the_certification() {
    let mut body = lofted_prism();
    let (_, first) = minted_face(&body, |s| s.spline_chart().is_some());
    let cycle = body.loop_cycle(first).unwrap();
    let (he1, he2) = (cycle[0], cycle[2]);
    let p1 = start_point(&body, he1);
    let before = format!("{body:?}");
    let refused = body
        .mef(
            topo::construction::MefSite::Chords { he1, he2 },
            EdgeCurveSpec::line_between(p1, p1 + Vec3::new(0.3, 0.3, 0.3)),
            topo::construction::FaceSurface::Inherit,
            tol(),
        )
        .unwrap_err();
    assert!(
        matches!(refused, EulerOpError::DescriptionUncertified { .. }),
        "{refused:?}"
    );
    assert_eq!(format!("{body:?}"), before);
}

/// **A null edge described on a spline wall leaves every image and every
/// joint away from it as `mev_null` left them.** A null strut on the lofted prism's minted wall
/// leaves it missing the strut's two rows; the edge's first description
/// would mint them, and on a spline chart those rows derive only
/// through the fitted lane, which `set_edge_curve` does not carry. The
/// door describes the edge, and drops the elements of the joints into and
/// out of its halves, which were read across a point and are the
/// described edge's to decide: the two
/// `MissingCache` findings stand, beside the refusal the wall's
/// re-derivation meets — the circle is no arc rim of the chart, and a
/// circle the door places at the vertex leaves the wall, so the wall's
/// incidence read shows it off the chart and the minting pass could not
/// state those rows either — and no other row moves.
#[test]
fn a_null_edge_described_on_a_spline_wall_leaves_every_other_row_as_found() {
    let mut body = lofted_prism();
    let (_, he) = minted_face(&body, |s| s.spline_chart().is_some());
    let p = start_point(&body, he);
    let null = body
        .mev_null(
            MevSite::Fan { he1: he, he2: he },
            topo::construction::NewVertexSide::Above,
        )
        .unwrap();
    let halves = [null.he_plus, null.he_minus];
    let beside: Vec<HalfEdgeKey> = halves
        .into_iter()
        .chain(halves.map(|h| body.get_half_edge(h).unwrap().next))
        .collect();
    let rows = |b: &Body<f64>| {
        format!(
            "{:?} {:?}",
            b.pcurves().collect::<Vec<_>>(),
            b.joints()
                .filter(|(h, _)| !beside.contains(h))
                .collect::<Vec<_>>()
        )
    };
    let before = rows(&body);
    // The unit circle about `p + x̂`, normal `ẑ`, a whole turn from `p`.
    let circle = geom::Circle::new(
        geom::Frame::new(
            p + geom_core::Vec3::unit_x(),
            geom_core::Vec3::unit_z(),
            -geom_core::Vec3::unit_x(),
        ),
        geom_core::Size::one(),
    );
    let whole = EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(geom::Curve3::Circle(circle)),
        0.0,
        circle.period().length(),
    )
    .unwrap();
    body.set_edge_curve(null.edge, whole, tol()).unwrap();
    assert_eq!(rows(&body), before, "no other row moves");
    assert!(
        beside.iter().all(|&h| body.joint(h).is_none()),
        "no joint beside the described edge keeps what it was read as"
    );
    let findings = validate_pcurves(&body, band());
    let mut missing: Vec<HalfEdgeKey> = Vec::new();
    let mut why = Vec::new();
    for f in &findings {
        match *f {
            topo::PcurveMintError::MissingCache { half_edge } => missing.push(half_edge),
            topo::PcurveMintError::Certify {
                half_edge,
                ref error,
            } if matches!(
                geom_brep::IncidenceRead::of(error),
                Some(geom_brep::IncidenceRead::Off(_))
            ) && topo::readback::edge_carrier_kind(
                &body,
                body.get_half_edge(half_edge).unwrap().edge,
            ) == Ok(geom::CurveKind::Circle) =>
            {
                why.push(half_edge);
            }
            ref other => panic!("only the gaps and why they are gaps, got {other:?}"),
        }
    }
    missing.sort();
    let mut want = vec![null.he_plus, null.he_minus];
    want.sort();
    assert_eq!(missing, want);
    assert!(
        matches!(why.as_slice(), [he] if want.contains(he)),
        "the wall's re-derivation reads the described circle off the chart: {findings:?}"
    );
    // A carrier off its face ends as its incidence read at the door that
    // reads it: the stored culprit at rest, the kernel's defect at a build.
    let iso = findings
        .iter()
        .find(|f| matches!(f, topo::PcurveMintError::Certify { .. }))
        .unwrap()
        .clone();
    let topo::PcurveMintError::Certify { ref error, .. } = iso else {
        unreachable!()
    };
    let read = geom_brep::IncidenceRead::of(error).expect("an incidence refusal");
    assert!(read.is_definite(), "the circle is decided off the wall");
    let at_rest = topo::ValidationError::Pcurve {
        finding: iso.clone(),
    }
    .render(geom_brep::recourse::Reading::AtRest);
    assert!(
        at_rest.ends_with(&read.ending(geom_brep::recourse::Reading::AtRest)),
        "{at_rest}"
    );
    let wall = body.face_of_half_edge(why[0]).unwrap();
    let built = topo::mint_pcurves_of(&mut body, &[wall], tol())
        .unwrap_err()
        .render(geom_brep::recourse::Reading::Build);
    assert!(
        built.ends_with(&read.ending(geom_brep::recourse::Reading::Build)),
        "{built}"
    );
}

/// **An operator on a spline wall a null edge holds open leaves it as
/// found**, the answer the edge's description gives it. The strut that
/// refuses `SplineChart` on the complete wall is taken once a null
/// strut hangs on the same loop: the wall is incomplete already, and a
/// refusal would strand the pipeline mid-surgery with its null edge.
/// No image moves, nor any element but the joint the strut re-links,
/// and the wall misses the null strut's two rows and the
/// new strut's two.
/// The new strut leaves the wall, so the wall's incidence read shows it
/// off the chart, and its image refuses as that read (`IncidenceRead::Off`).
#[test]
fn a_strut_on_a_spline_wall_a_null_edge_holds_open_leaves_its_rows_as_found() {
    let mut body = lofted_prism();
    let (_, he) = minted_face(&body, |s| s.spline_chart().is_some());
    let null = body
        .mev_null(
            MevSite::Fan { he1: he, he2: he },
            topo::construction::NewVertexSide::Above,
        )
        .unwrap();
    // The strut is spliced before `he`, so the joint into `he` is
    // re-linked and keeps no element; every other image and element
    // stands.
    let images = |b: &Body<f64>| format!("{:?}", b.pcurves().collect::<Vec<_>>());
    let elements = |b: &Body<f64>| {
        format!(
            "{:?}",
            b.joints().filter(|(h, _)| *h != he).collect::<Vec<_>>()
        )
    };
    let before = (images(&body), elements(&body));
    let strut = body
        .mev_line(
            MevSite::Fan { he1: he, he2: he },
            start_point(&body, he) + Vec3::new(0.0, 0.0, 0.25),
            tol(),
        )
        .expect("the held-open wall takes the strut");
    assert_eq!(
        (images(&body), elements(&body)),
        before,
        "no image moves, and no element but the re-linked joint's"
    );
    assert_eq!(body.joint(he), None, "the re-linked joint keeps no element");
    let mut missing: Vec<HalfEdgeKey> = validate_pcurves(&body, band())
        .into_iter()
        .map(|f| match f {
            topo::PcurveMintError::MissingCache { half_edge } => half_edge,
            other => panic!("only missing rows are reported, got {other:?}"),
        })
        .collect();
    // The strut leaves the wall, so no iso line holds it, and the general
    // lane's incidence read shows it off the chart: nothing here can
    // store it.
    for h in [strut.he_plus, strut.he_minus] {
        let got = topo::pcurve_of(&body, h, band());
        let kinds = (
            topo::readback::face_carrier_kind(&body, body.face_of_half_edge(h).unwrap()).unwrap(),
            topo::readback::edge_carrier_kind(&body, body.get_half_edge(h).unwrap().edge).unwrap(),
        );
        assert_eq!(
            kinds,
            (geom::SurfaceKind::Nurbs, geom::CurveKind::Line),
            "{h:?}: the strut is a line on the spline wall"
        );
        assert!(
            matches!(
                &got,
                Err(topo::PcurveMintError::Certify { error, .. })
                    if error.chart_carrier_kinds() == Some(kinds)
            ),
            "{h:?}: the refusal names the strut's chart and carrier: {got:?}"
        );
        assert!(
            matches!(
                &got,
                Err(topo::PcurveMintError::Certify { error, .. })
                    if matches!(geom_brep::IncidenceRead::of(error), Some(geom_brep::IncidenceRead::Off(_)))
            ),
            "{h:?}: the strut is read off the wall: {got:?}"
        );
    }
    missing.sort();
    let mut want = vec![null.he_plus, null.he_minus, strut.he_plus, strut.he_minus];
    want.sort();
    assert_eq!(missing, want);
}

/// **A kill that re-describes a certified member drops that member's rows
/// on a spline wall, and no other.** On the lofted prism, every edge with a half on a
/// minted wall — each rim and each vertical seam — is split at its
/// mid-parameter, and the first piece is killed toward the split,
/// listing the second, certified, with the line between its merged
/// ends. The kill re-mints a listed member's faces, but the site mint
/// derives a spline chart's rows only through the fitted lane it does
/// not carry, so the member's halves there go rowless for the finish:
/// the kill returns `Ok` rather than refusing `SplineChart`, all that
/// tier 3 misses is a row of the member on a wall or the element of the
/// joint out of it, and no image another half on a wall stores moves.
/// The listed member, a straight edge on the wall, derives the exact
/// iso line it lies on: a seam its boundary column, a rim its row.
#[test]
fn a_kill_re_describing_a_certified_member_drops_its_rows_on_a_spline_wall() {
    let base = lofted_prism();
    let face_of = |b: &Body<f64>, h: HalfEdgeKey| {
        let lk = b.get_half_edge(h).unwrap().parent_loop;
        b.get_loop(lk).unwrap().face
    };
    let on_spline = |b: &Body<f64>, h: HalfEdgeKey| {
        b.face_surface(face_of(b, h))
            .unwrap()
            .spline_chart()
            .is_some()
    };
    let wall_images = |b: &Body<f64>, killed: &[HalfEdgeKey]| {
        format!(
            "{:?}",
            b.pcurves()
                .filter(|(h, _)| !killed.contains(h) && on_spline(b, *h))
                .collect::<Vec<_>>()
        )
    };
    let (mut rims, mut seams) = (0, 0);
    for (edge, e) in base.edges() {
        let seam = match [e.he_plus, e.he_minus].map(|h| on_spline(&base, h)) {
            [true, true] => true,
            [true, false] | [false, true] => false,
            [false, false] => continue,
        };
        if seam {
            seams += 1;
        } else {
            rims += 1;
        }
        let mut body = base.clone();
        let (t0, t1) = body
            .get_curve_geom(e.curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap()
            .params();
        body.split_edge(edge, 0.5 * (t0 + t1), tol()).unwrap();
        let kill = body.get_edge(edge).unwrap().he_plus;
        let listed: Vec<_> = body
            .kev_merged_members(kill)
            .unwrap()
            .into_iter()
            .map(|m| (m.edge, EdgeCurveSpec::line_between(m.start, m.end)))
            .collect();
        let [(member, _)] = listed.as_slice() else {
            panic!("{edge:?}: the split vertex's fan is the second piece alone: {listed:?}")
        };
        assert!(
            body.get_curve_geom(body.get_edge(*member).unwrap().curve)
                .and_then(topo::CurveGeom::certified)
                .is_some(),
            "{edge:?}: the listed member is certified"
        );
        let m = body.get_edge(*member).unwrap();
        let own = [kill, body.mate(kill).unwrap(), m.he_plus, m.he_minus];
        let before = wall_images(&body, &own);
        body.kev_describing(kill, &listed, tol())
            .unwrap_or_else(|e| panic!("{edge:?}: the kill refused {e:?}"));
        assert_eq!(
            wall_images(&body, &own),
            before,
            "{edge:?}: no other image a spline wall stores moves"
        );
        // The member the kill re-described with `line_between` is a
        // straight edge on the wall: a seam derives its exact boundary
        // column, a rim its row, each from the probe a quarter span in.
        let half = body.get_edge(*member).unwrap();
        for h in [half.he_plus, half.he_minus] {
            if !on_spline(&body, h) {
                continue;
            }
            assert!(body.pcurve(h).is_none(), "{edge:?}: a stale row");
            let derived = topo::pcurve_of(&body, h, band());
            let Ok(Pcurve::IsoLine { line, rate, .. }) = derived else {
                panic!("{edge:?}: the member's wall image is an iso line: {derived:?}")
            };
            let column = line.axis == geom_brep::ChartAxis::U && rate != 0.0;
            let row = line.axis == geom_brep::ChartAxis::V && rate != 0.0;
            assert!(
                if seam { column } else { row },
                "{edge:?}: a {} takes its {}: {derived:?}",
                if seam { "seam" } else { "rim" },
                if seam { "column" } else { "row" }
            );
        }
        let own = [half.he_plus, half.he_minus];
        let owed = own.map(|h| [h, body.get_half_edge(h).unwrap().next]);
        let findings = validate_pcurves(&body, band());
        assert!(
            findings.iter().all(|f| match *f {
                PcurveMintError::MissingCache { half_edge } => {
                    on_spline(&body, half_edge) && owed.as_flattened().contains(&half_edge)
                }
                _ => false,
            }),
            "{edge:?}: only the member's rows on a wall are owed: {findings:?}"
        );
    }
    assert_eq!((rims, seams), (8, 4), "every rim and every seam is a case");
}

/// **A re-parameterization of a certified edge drops its rows on a spline
/// wall, and no other.** On the lofted prism, every edge with a half on a minted
/// wall — each rim and each vertical seam — is re-described by the line
/// between its ends, its parameter shifted by one: the same points,
/// another interval. `set_edge_curve` re-mints the faces of a certified
/// edge it describes, but the site mint derives a spline chart's
/// rows only through the fitted lane it does not carry, so the edge's
/// halves there go rowless for the finish: the door returns `Ok` rather
/// than refusing `SplineChart`, and no other image a wall stores moves.
#[test]
fn a_re_parameterized_certified_edge_drops_its_rows_on_a_spline_wall() {
    let base = lofted_prism();
    let on_spline = |b: &Body<f64>, h: HalfEdgeKey| {
        let lk = b.get_half_edge(h).unwrap().parent_loop;
        b.face_surface(b.get_loop(lk).unwrap().face)
            .unwrap()
            .spline_chart()
            .is_some()
    };
    let wall_images = |b: &Body<f64>, own: [HalfEdgeKey; 2]| {
        format!(
            "{:?}",
            b.pcurves()
                .filter(|(h, _)| !own.contains(h) && on_spline(b, *h))
                .collect::<Vec<_>>()
        )
    };
    let mut cases = 0;
    for (edge, e) in base.edges() {
        if !(on_spline(&base, e.he_plus) || on_spline(&base, e.he_minus)) {
            continue;
        }
        cases += 1;
        let mut body = base.clone();
        let (p0, p1) = (
            start_point(&body, e.he_plus),
            start_point(&body, e.he_minus),
        );
        let mut spec = EdgeCurveSpec::line_between(p0, p1);
        let Curve3::Line(geom::Line { origin, dir }) = *spec.carrier else {
            unreachable!("line_between builds a line")
        };
        spec.carrier = geom_brep::StatedCurve::new(Curve3::line(origin - dir.get(), dir));
        spec.param_start += 1.0;
        spec.param_end += 1.0;
        let own = [e.he_plus, e.he_minus];
        let before = wall_images(&body, own);
        body.set_edge_curve(edge, spec, tol())
            .unwrap_or_else(|e| panic!("{edge:?}: the description refused {e:?}"));
        assert_eq!(
            wall_images(&body, own),
            before,
            "{edge:?}: no other image a spline wall stores moves"
        );
        for h in own.into_iter().filter(|&h| on_spline(&body, h)) {
            assert!(body.pcurve(h).is_none(), "{edge:?}: a stale row");
        }
    }
    assert_eq!(cases, 12, "every rim and every seam is a case");
}
