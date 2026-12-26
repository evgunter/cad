//! **A wall–wall seam on a spline chart takes the column it lies on**,
//! whichever way the chart's `v` runs against its neighbour's.
//!
//! The fixture is a loft of a profile with one semicircular edge: four
//! spline walls whose vertical seams are each described as an `IsoLine`
//! image on the NEIGHBOURING wall's chart. Re-charting the arc wall onto
//! the same surface reversed in `v` (and, for the second row, in `u`
//! too), each reversed direction on `[−1, 0]`, leaves every seam on it running against the neighbour's `v`
//! map: the column that carries the stated map verbatim does not hold
//! the carrier, and the one that runs the other way does.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::semicircle_wall::{
    arc_wall, band, derived, in_band, recharted, semicircle_prism, tol, wall_half_edges,
};
use geom::{NurbsSurface, Surface};
use geom_brep::EdgeDescriptionSpec;
use geom_core::{Point2, Point3};
use profile::test_support::bulge_loop;
use std::sync::Arc;
use sweep::test_support::stacked_at;
use topo::construction::Construct;
use topo::{Body, FaceKey, HalfEdgeKey, Pcurve};

/// One stored wall row: its kind, its `p0`, and its moving channel.
type Row = (&'static str, (f64, f64), (f64, f64));

/// The minted wall's rows, sorted: the two seams are columns and the
/// two rims are rows.
fn stored_rows(body: &Body<f64>, wall: FaceKey) -> Vec<Row> {
    let mut rows: Vec<_> = wall_half_edges(body, wall)
        .into_iter()
        .map(|h| {
            match body
                .pcurve(h)
                .unwrap_or_else(|| panic!("{h:?}: the mint stores the wall's row"))
                .pcurve()
            {
                image @ Pcurve::IsoLine { .. } => {
                    let (p0, pl) = image.iso_line_form().expect("an IsoLine has a line form");
                    ("column", (p0.x, p0.y), (pl.x, pl.y))
                }
                image @ Pcurve::IsoArc { .. } => {
                    let (p0, pd) = image.iso_arc_segment().expect("an IsoArc has a segment");
                    ("rim", (p0.x, p0.y), (pd.x, pd.y))
                }
                other => panic!("{h:?}: the wall's rows are exact iso images: {other:?}"),
            }
        })
        .collect();
    rows.sort_by(|a, b| a.partial_cmp(b).unwrap());
    rows
}

/// **A wall reversed in `v`: each seam takes the column that runs
/// against the neighbour's `v`.** The mint stores every wall row: the
/// two seams on columns `u = 0` and `u = 1` running from `v = 0` down
/// to `v = −1`, and the two rims each on its row negated, running with
/// `u`. The native wall is the control, with every row forward.
#[test]
fn a_wall_reversed_in_v_takes_its_seams_reversed() {
    let body = semicircle_prism::<f64>();
    let wall = arc_wall(&body);
    let mut native = body.clone();
    assert_eq!(
        topo::mint_pcurves(&mut native, tol()),
        Ok(()),
        "the control mints"
    );
    let forward = stored_rows(&native, wall);
    assert_eq!(
        forward
            .iter()
            .filter(|r| r.0 == "column")
            .collect::<Vec<_>>(),
        [
            &("column", (0.0, 0.0), (0.0, 1.0)),
            &("column", (1.0, 0.0), (0.0, 1.0))
        ],
        "the control: each seam lies on its boundary column, running with v"
    );

    let mut reversed = recharted(&body, wall, |n| n.reversed_v(), true);
    assert_eq!(
        topo::mint_pcurves(&mut reversed, tol()),
        Ok(()),
        "the mint stores the reversed wall's rows"
    );
    let got = stored_rows(&reversed, wall);
    let columns: Vec<_> = got.iter().filter(|r| r.0 == "column").collect();
    assert_eq!(
        columns,
        [
            &("column", (0.0, 0.0), (0.0, -1.0)),
            &("column", (1.0, 0.0), (0.0, -1.0))
        ],
        "each seam runs down its column, against the neighbour's v"
    );
    let rims: Vec<_> = got
        .iter()
        .filter(|r| r.0 == "rim")
        .map(|r| (r.1, r.2))
        .collect();
    let mut rims_forward: Vec<_> = forward
        .iter()
        .filter(|r| r.0 == "rim")
        .map(|r| ((r.1.0, 0.0 - r.1.1), r.2))
        .collect();
    rims_forward.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(
        rims, rims_forward,
        "each rim keeps its row, at v negated, still with u"
    );
}

/// **A wall reversed in `u` and `v`: every row runs reversed.** Each
/// row of the wall is the native one negated in both channels, on
/// `[−1, 0]²`, and the mint stores them all.
#[test]
fn a_wall_reversed_in_u_and_v_takes_its_seams_reversed() {
    let body = semicircle_prism::<f64>();
    let wall = arc_wall(&body);
    let mut reversed = recharted(&body, wall, |n| n.reversed_u().reversed_v(), false);
    assert_eq!(
        topo::mint_pcurves(&mut reversed, tol()),
        Ok(()),
        "the mint stores the twice-reversed wall's rows"
    );
    let got = stored_rows(&reversed, wall);
    assert_eq!(
        got,
        [
            ("column", (-1.0, 0.0), (0.0, -1.0)),
            ("column", (0.0, 0.0), (0.0, -1.0)),
            ("rim", (0.0, -1.0), (-1.0, 0.0)),
            ("rim", (0.0, 0.0), (-1.0, 0.0)),
        ],
        "every row is the native one negated in u and v"
    );
}

/// The wall's two seams: the half-edges the native mint stores as a
/// column (`u` held).
fn seams(body: &Body<f64>, wall: FaceKey) -> Vec<HalfEdgeKey> {
    let mut native = body.clone();
    topo::mint_pcurves(&mut native, tol()).expect("the native prism mints");
    wall_half_edges(&native, wall)
        .into_iter()
        .filter(|&h| {
            matches!(
                native.pcurve(h).map(|c| c.pcurve().clone()),
                Some(Pcurve::IsoLine { line, .. }) if line.axis == geom_brep::ChartAxis::U
            )
        })
        .collect()
}

/// **An in-band candidate does not block a later one that holds.** A
/// flat wall re-charted onto its plane stretched `in_band()` past each
/// seam: the stated column at each chart boundary sits inside the band
/// at the probe, and the column the start's foot names holds exactly.
/// Each seam takes that interior column, which certifies: a band's width
/// from the chart boundary the seam class reads it by the collapse.
#[test]
fn a_seam_inside_a_chart_a_hair_wider_takes_its_interior_column() {
    let body = semicircle_prism::<f64>();
    let arc = arc_wall(&body);
    let (flat, chart) = body
        .faces()
        .filter(|(f, _)| *f != arc)
        .find_map(|(f, _)| match body.face_surface(f) {
            Ok(Surface::Nurbs(n)) if n.control().iter().all(|p| p.y == 0.0) => {
                Some((f, Arc::clone(n)))
            }
            _ => None,
        })
        .expect("the prism has a flat wall on y = 0");
    let xs: Vec<f64> = chart.control().iter().map(|p| p.x).collect();
    let (x0, x1) = xs
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| {
            (a.min(x), b.max(x))
        });
    let (centre, half) = (0.5 * (x0 + x1), 0.5 * (x1 - x0));
    let stretch = (half + in_band()) / half;
    let wider = recharted(
        &body,
        flat,
        |n| n.map_points(|p| Point3::new(centre + (p.x - centre) * stretch, p.y, p.z)),
        false,
    );
    let seams = seams(&body, flat);
    assert_eq!(seams.len(), 2, "the flat wall has two seams");
    let inset = in_band() / (2.0 * (half + in_band()));
    for h in seams {
        let image = derived(&wider, h).unwrap();
        let Pcurve::IsoLine { line, .. } = image else {
            panic!("{h:?}: a straight seam takes an iso line: {image:?}")
        };
        assert_eq!(
            line.axis,
            geom_brep::ChartAxis::U,
            "{h:?}: a column holds u: {line:?}"
        );
        let off = line.value.min(1.0 - line.value);
        assert!(
            (off - inset).abs() < 1e-12,
            "{h:?}: the column the foot names, {inset:e} inside the boundary: {}",
            line.value
        );
        let edge = wider.get_half_edge(h).unwrap().edge;
        let curve = wider
            .get_curve_geom(wider.get_edge(edge).unwrap().curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap();
        let (t0, t1) = curve.params();
        let surface = wider.face_surface(flat).unwrap();
        geom_brep::PcurveCache::certify(image, t0, t1, curve.carrier(), surface, band())
            .unwrap_or_else(|e| panic!("{h:?}: the interior column certifies: {e:?}"));
    }
}

/// **A circle stated as an iso LINE on a spline chart is refused at
/// the door.** The wall-seam arm hands any carrier its stated image
/// does not place to the boundary-iso schedule, whose only exact class
/// for a circle is the arc rim; no row reaches that path, because no
/// door certifies a circle as an `IsoLine` image of a spline chart (the
/// chart's own rim is an `IsoArc`, on its rational parameter). If a
/// door ever does, this goes red and the path is owed a row.
#[test]
fn a_circle_stated_as_an_iso_line_on_a_spline_chart_is_refused_at_the_door() {
    let mut body = semicircle_prism::<f64>();
    let wall = arc_wall(&body);
    let wall_key = body.get_face(wall).unwrap().surface;
    let (edge, geom) = body
        .edges()
        .find_map(|(e, edge)| {
            let curve = body
                .get_curve_geom(edge.curve)
                .and_then(topo::CurveGeom::certified)?;
            matches!(curve.carrier(), geom::Curve3::Circle(..)).then(|| (e, curve.clone()))
        })
        .expect("the prism has an arc rim");
    let (t0, t1) = geom.params();
    let slope = 1.0 / (t1 - t0);
    let mut spec = geom.restated_spec();
    spec.description = EdgeDescriptionSpec::Chart {
        surface: wall_key,
        image: Some(Box::new(Pcurve::IsoLine {
            line: geom_brep::ChartLine::row(0.0),
            at0: -slope * t0,
            rate: slope,
        })),
        wrap: false,
        declared: None,
    };
    let before = format!("{body:?}");
    let refused = body.set_edge_curve(edge, spec, tol());
    assert!(
        matches!(
            refused,
            Err(topo::EulerOpError::DescriptionUncertified { .. })
        ),
        "a circle is no iso line of a rational chart: {refused:?}"
    );
    assert_eq!(format!("{body:?}"), before, "the body is untouched");
}

/// **Without a foot, a sub-seam takes its stated column.** At `Dual64`
/// no lane measures a chart foot, so the only column a seam's own
/// candidates offer is the stated one at each chart boundary. Splitting
/// a seam leaves two sub-edges whose stated `v` map is the parent's
/// restricted, which the whole-domain closed forms do not match. Each
/// child, on each of its two walls, derives its boundary column with
/// that map; without the stated candidates it would fall to `General`,
/// which a dual refuses.
#[test]
fn at_a_dual_a_split_seam_takes_its_stated_column() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Dual64, Real};
    let v = |x: f64, y: f64, bulge: f64| (Point2::new(x, y), bulge);
    let profile = || {
        vec![bulge_loop(vec![
            v(0.0, 0.0, 0.0),
            v(2.0, 0.0, 1.0),
            v(2.0, 2.0, 0.0),
            v(0.0, 2.0, 0.0),
        ])]
    };
    let mut body = sweep::loft_body::<Dual64>(
        &sweep::test_support::lift_sections::<Dual64>(&[profile(), profile()]),
        &sweep::test_support::lift_places::<Dual64>(
            &stacked_at(&[0.0, 1.0]),
            geom_core::Tol::witness(),
        ),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .expect("the dual prism builds")
    .body
    .into_body();
    let seam = body
        .pcurves()
        .find(|(_, c)| matches!(c.pcurve(), Pcurve::IsoLine { line, .. } if line.axis == geom_brep::ChartAxis::U))
        .map(|(h, _)| body.get_half_edge(h).unwrap().edge)
        .expect("the prism has a seam on a column");
    let (t0, t1) = body
        .get_curve_geom(body.get_edge(seam).unwrap().curve)
        .and_then(topo::CurveGeom::certified)
        .unwrap()
        .params();
    let made = body
        .split_edge(seam, (t0 + t1) * Dual64::from_f64(0.5), tol())
        .expect("the seam splits");
    let band = geom_core::Band::linear(tol()).unwrap();
    let halves = [seam, made.new_edge].into_iter().flat_map(|e| {
        let edge = body.get_edge(e).unwrap();
        [edge.he_plus, edge.he_minus]
    });
    // The half on a wall stored as a plane has no column to take.
    let on_a_net = |h: &topo::HalfEdgeKey| {
        let face = body
            .get_loop(body.get_half_edge(*h).unwrap().parent_loop)
            .unwrap()
            .face;
        matches!(body.face_surface(face), Ok(geom::Surface::Nurbs(_)))
    };
    let halves: Vec<_> = halves.filter(on_a_net).collect();
    assert!(!halves.is_empty(), "the seam bounds a net");
    for h in halves {
        let mut fresh = body.clone();
        fresh.detach_pcurve(h);
        let got = topo::pcurve_of(&fresh, h, band);
        let Ok(Pcurve::IsoLine { line, rate, .. }) = got else {
            panic!("{h:?}: a sub-seam takes its column: {got:?}")
        };
        assert!(
            line.axis == geom_brep::ChartAxis::U
                && rate.lo() != 0.0
                && [0.0, 1.0].contains(&line.value.lo()),
            "{h:?}: on a boundary column, v moving: {line:?} at rate {rate:?}"
        );
    }
}

/// **A stated column is offered before the closed forms.** Split a
/// seam at `t = 1/6` and `t = 1/2`: the middle child's stated map is
/// the parent's, `v = t`, and the whole-domain closed form for it is
/// `v = 3(t − 1/6)`. The two are different lines through the same
/// point at the probe (`t = 1/4`, `v = 1/4`), so both hold there, and
/// the order decides. Each of the child's halves derives the stated
/// map, which certifies; the closed form does not.
#[test]
fn a_stated_column_is_offered_before_the_closed_form_it_crosses() {
    let mut body = semicircle_prism::<f64>();
    let seam = body
        .pcurves()
        .find(|(_, c)| matches!(c.pcurve(), Pcurve::IsoLine { line, .. } if line.axis == geom_brep::ChartAxis::U))
        .map(|(h, _)| body.get_half_edge(h).unwrap().edge)
        .expect("the prism has a seam on a column");
    let params = |b: &Body<f64>, e| {
        b.get_curve_geom(b.get_edge(e).unwrap().curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap()
            .params()
    };
    assert_eq!(params(&body, seam), (0.0, 1.0), "the seam runs t = 0..1");
    let upper = body.split_edge(seam, 1.0 / 6.0, tol()).unwrap().new_edge;
    let middle = [upper, body.split_edge(upper, 0.5, tol()).unwrap().new_edge]
        .into_iter()
        .find(|&e| params(&body, e) == (1.0 / 6.0, 0.5))
        .expect("the middle child spans t = 1/6 .. 1/2");
    let (t0, t1) = params(&body, middle);
    let edge = body.get_edge(middle).unwrap();
    for h in [edge.he_plus, edge.he_minus] {
        let face = body.face_of_half_edge(h).unwrap();
        let chart = body.face_surface(face).unwrap().clone();
        let image = derived(&body, h).unwrap();
        let Pcurve::IsoLine { line, at0, rate } = image else {
            panic!("{h:?}: a sub-seam takes an iso line: {image:?}")
        };
        assert_eq!(
            (line.axis, rate, at0),
            (geom_brep::ChartAxis::U, 1.0, 0.0),
            "{h:?}: the stated map v = t, not the closed form through the same probe point"
        );
        let curve = body
            .get_curve_geom(edge.curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap();
        geom_brep::PcurveCache::certify(image, t0, t1, curve.carrier(), &chart, band())
            .unwrap_or_else(|e| panic!("{h:?}: the stated column certifies: {e:?}"));
    }
}

/// The prism's flat wall on `y = 0`, re-charted onto the same plane
/// with its `v` knots moved `in_band()`: the chart now answers at
/// `v + δ` what it answered at `v`, so every seam's stated `v` map (the
/// old chart's) misses its carrier by `δ` metres, inside the band,
/// while the chart's own whole-domain columns are exact.
fn flat_wall_shifted_in_v(body: &Body<f64>) -> (Body<f64>, FaceKey) {
    let arc = arc_wall(body);
    let flat = body
        .faces()
        .filter(|(f, _)| *f != arc)
        .find_map(|(f, _)| match body.face_surface(f) {
            Ok(Surface::Nurbs(n)) if n.control().iter().all(|p| p.y == 0.0) => Some(f),
            _ => None,
        })
        .expect("the prism has a flat wall on y = 0");
    let shifted = recharted(
        body,
        flat,
        |n| {
            let kv = n.knots_v_f64_interim();
            let moved: Vec<f64> = kv.knots().iter().map(|k| k + in_band()).collect();
            NurbsSurface::new(
                n.knots_u_f64_interim().clone(),
                geom_core::spline::KnotVector::clamped(moved, kv.degree()).unwrap(),
                n.control().to_vec(),
                n.weights().to_vec(),
            )
            .unwrap()
        },
        false,
    );
    (shifted, flat)
}

/// **An in-band stated column does not outrank a closed form that
/// holds.** On the shifted flat wall each seam's stated columns (at the
/// boundary and at the foot) sit inside the band at the probe, and the
/// chart's own boundary column holds exactly. Each seam takes that
/// column, `v` running over the shifted domain.
#[test]
fn an_in_band_stated_column_gives_way_to_a_closed_form_that_holds() {
    let body = semicircle_prism::<f64>();
    let (shifted, flat) = flat_wall_shifted_in_v(&body);
    for h in seams(&body, flat) {
        let got = derived(&shifted, h);
        let Ok(Pcurve::IsoLine { line, at0, rate }) = got else {
            panic!("{h:?}: the closed-form column holds: {got:?}")
        };
        assert!(
            line.axis == geom_brep::ChartAxis::U && (rate - 1.0).abs() < 1e-12 && at0 == in_band(),
            "{h:?}: the chart's own column, v from δ: {line:?} from {at0:?} at rate {rate:?}"
        );
    }
}

/// **A split seam whose stated column is in band takes its `General`
/// image.** Split a seam of the shifted flat wall at its midpoint: each
/// child's stated columns still sit inside the band, and the
/// whole-domain closed forms are now definitely off (they would map half
/// the seam onto all of `v`). A spline seam is offered no measured
/// column, so nothing is shown: the pick is a lane choice (D3), and the
/// child takes its `General` image, as one decided off every column
/// would (`a_wall_row_read_in_band_takes_the_lane_a_miss_takes` holds the
/// seam moved into the band whole).
#[test]
fn an_in_band_stated_column_with_nothing_shown_takes_the_general_image() {
    let body = semicircle_prism::<f64>();
    let (mut shifted, flat) = flat_wall_shifted_in_v(&body);
    let seam = seams(&body, flat)[0];
    let edge = shifted.get_half_edge(seam).unwrap().edge;
    let made = shifted
        .split_edge(edge, 0.5, tol())
        .expect("the seam splits");
    for e in [edge, made.new_edge] {
        let child = shifted.get_edge(e).unwrap();
        let on_flat = [child.he_plus, child.he_minus]
            .into_iter()
            .find(|&h| shifted.face_of_half_edge(h) == Some(flat))
            .expect("each child has a half on the flat wall");
        let got = derived(&shifted, on_flat);
        assert!(
            matches!(got, Ok(Pcurve::Fitted(_))),
            "{on_flat:?}: nothing shown, the child takes the general lane's fit: {got:?}"
        );
    }
}
