//! What a line placed by measured feet claims once the pick admits it
//! (`geom_core::solved::decide_admit_line`), and that picking in three
//! ladders answers and records as one ladder over the same candidates.
//!
//! The fixture is the triangle lamina `(0, 0) → (1, 0) → (1, 1)` on a flat
//! chart `S(u, v) = (2u, g(v), 0)`, whose moving map
//! `g(v) = v + v(v − 1/4)(v − 1)` is the identity at `0`, `1/4` and `1`, the
//! probe's three stations, and 1/16 m off it at the middle. The edge
//! `(1, 0) → (1, 1)` lies on the interior column `u = 1/2`, which only the
//! two ends' feet place.

use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{ChartImage, ChartLine, Pcurve};
use geom_core::k_stats::{Recorded, detached, splice};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Interval, Point3, Real, Tol, UnitVec3};

use super::PcurveMintRead;
use crate::body::Body;
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::entity::HalfEdgeKey;
use crate::props::AtRestPolicy;

/// The lamina, and the half of its edge on the column `u = 1/2`.
fn on_a_bent_column<T: AtRestPolicy>() -> (Body<T>, HalfEdgeKey) {
    let tol = Tol::witness();
    let pt = |(x, y): (f64, f64)| Point3::new(T::from_f64(x), T::from_f64(y), T::zero());
    let mut body = Body::<T>::new();
    let seed = body
        .mvfs(pt((0.0, 0.0)), geom_brep::FaceSense::ALONG)
        .unwrap();
    let line = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let cubic = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let bent = [0.0, 5.0 / 12.0, 5.0 / 12.0, 1.0];
    let net = NurbsSurface::new(
        Knots::from(line).fixture_at(Real::from_f64),
        Knots::from(cubic).fixture_at(Real::from_f64),
        [0.0, 2.0]
            .into_iter()
            .flat_map(|x| bent.map(|y| pt((x, y))))
            .collect(),
        vec![Real::one(); 8],
    )
    .unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Nurbs(Arc::new(net)),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let row = body
        .mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            pt((1.0, 0.0)),
            tol,
        )
        .unwrap();
    let column = body
        .mev_line(
            MevSite::Fan {
                he1: row.he_minus,
                he2: row.he_minus,
            },
            pt((1.0, 1.0)),
            tol,
        )
        .unwrap();
    let back = body
        .find_half_edge(seed.face, column.vertex, row.vertex)
        .unwrap();
    body.mef_chord(
        MefSite::Chords {
            he1: back,
            he2: row.he_plus,
        },
        tol,
    )
    .unwrap();
    let half = body.get_edge(column.edge).unwrap().he_plus;
    (body, half)
}

/// **An admitted line is on its carrier where it was probed, and nowhere
/// else until its certificate runs.** The derivation hands the line out
/// not yet certified ([`ChartImage::Image`]); at the edge's middle it is
/// 1/16 m off the edge, and the row's certificate refuses it, though the
/// carrier has a general image that certifies.
fn an_admitted_line_is_off_its_carrier_between_the_probed_points<T: AtRestPolicy>() {
    let (body, half) = on_a_bent_column::<T>();
    let band = Band::linear(Tol::witness()).unwrap();
    let got = super::derived_pcurve_of(&body, half, band);
    let Ok(ChartImage::Image { pcurve, t0, t1 }) = got else {
        panic!("the pick admits the measured column, uncertified: {got:?}");
    };
    assert!(
        matches!(&pcurve, Pcurve::IsoLine { line, .. } if line.axis == geom_brep::ChartAxis::U),
        "{pcurve:?}"
    );
    let (carrier, ..) = super::half_edge_carrier(&body, half).unwrap();
    let surface = super::half_edge_surface(&body, half).unwrap();
    let off = |share: f64| {
        let t = t0 + (t1 - t0) * T::from_f64(share);
        let uv = pcurve.eval(t);
        carrier
            .eval(t)
            .distance(surface.eval(uv.x, uv.y))
            .middle()
            .unwrap()
    };
    for probed in [0.0, 0.25, 1.0] {
        assert!(off(probed) <= band.zero(), "at {probed}: {}", off(probed));
    }
    assert!((off(0.5) - 0.0625).abs() < 1e-6, "{}", off(0.5));
    // The seam's dihedral reads its witness on that image, at the middle,
    // with no allowance and before any certificate.
    let edge = body.get_half_edge(half).unwrap().edge;
    let curve = body.proven_edge(edge).certified().cloned().unwrap();
    let side = super::seam_face(&body, half, &surface, Some(&curve), band);
    let Some(geom_brep::SeamFace::Spline {
        chart,
        uv: (u, v),
        allowance: None,
        ..
    }) = side.as_ref().map(|side| side.face())
    else {
        panic!("the seam's face is placed with no allowance: {side:?}");
    };
    let read = chart
        .eval(*u, *v)
        .distance(carrier.eval(geom::mid_param(t0, t1)))
        .middle()
        .unwrap();
    assert!((read - 0.0625).abs() < 1e-6, "{read}");
    let certified = geom_brep::PcurveCache::certify(pcurve, t0, t1, &carrier, &surface, band);
    assert!(certified.is_err(), "{certified:?}");
    let general = super::admit_general_image(&carrier, (t0, t1), &surface, band);
    assert!(general.is_ok(), "{general:?}");
}

#[test]
fn an_admitted_line_is_off_its_carrier_between_the_probed_points_at_f64() {
    an_admitted_line_is_off_its_carrier_between_the_probed_points::<f64>();
}

#[test]
fn an_admitted_line_is_off_its_carrier_between_the_probed_points_at_interval() {
    an_admitted_line_is_off_its_carrier_between_the_probed_points::<Interval>();
}

/// The iso column at `x` on a unit flat chart under the line `x = 0`,
/// whose probe reads `|x|`; NaN poisons it.
fn answers_and_records_as_one_ladder<T: AtRestPolicy>() {
    let band = Band::linear(Tol::witness()).unwrap();
    let unit = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let chart = Surface::Nurbs(Arc::new(
        NurbsSurface::new(
            Knots::from(unit()).fixture_at(Real::from_f64),
            Knots::from(unit()).fixture_at(Real::from_f64),
            [(-1.0, 0.0), (-1.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
                .map(|(x, y)| Point3::new(T::from_f64(x), T::from_f64(y), T::zero()))
                .to_vec(),
            vec![Real::one(); 4],
        )
        .unwrap(),
    ));
    let carrier = Curve3::Line(geom::Line {
        origin: Point3::new(T::zero(), T::zero(), T::zero()),
        dir: UnitVec3::exact_y(),
    });
    let span = (T::zero(), T::one());
    // The chart's x is 2u − 1.
    let in_band = f64::midpoint(band.zero(), band.escalate());
    let kinds = [0.0, in_band, 0.25, f64::NAN].map(|miss| 0.5 + 0.5 * miss);
    let held = |u: f64| Pcurve::IsoLine {
        line: ChartLine::column(T::from_f64(u)),
        at0: T::zero(),
        rate: T::one(),
    };
    let measured = |u: f64| geom_brep::MeasuredLine::Column {
        foot: geom_core::Point2::new(u, 0.0),
        at0: T::zero(),
        rate: T::one(),
    };
    let what = PcurveMintRead::SeamColumn;
    let read = |work: &dyn Fn() -> Option<Pcurve<T>>| -> (String, Recorded) {
        let (got, log) = detached(work);
        let recorded = log.recorded().clone();
        splice(log);
        (format!("{got:?}"), recorded)
    };
    let mut cases = 0;
    // Every run of up to four kinds, cut into three groups every way.
    for len in 0..=4_u32 {
        for code in 0..4_usize.pow(len) {
            let all: Vec<f64> = (0..len).map(|i| kinds[code / 4_usize.pow(i) % 4]).collect();
            let one = read(&|| {
                geom_brep::probe_pick(
                    what,
                    &carrier,
                    span,
                    &chart,
                    band,
                    all.iter().map(|&u| held(u)),
                )
                .ok()
                .flatten()
            });
            for a in 0..=all.len() {
                for b in a..=all.len() {
                    let pick = |us: &[f64]| {
                        geom_brep::probe_pick(
                            what,
                            &carrier,
                            span,
                            &chart,
                            band,
                            us.iter().map(|&u| held(u)),
                        )
                        .ok()
                        .flatten()
                    };
                    let door = |us: &[f64]| {
                        use geom_brep::FittedLaneOf as _;
                        T::fitted_lane()
                            .unwrap()
                            .admit_line(
                                what,
                                &carrier,
                                span,
                                &chart,
                                band,
                                us.iter().map(|&u| measured(u)).collect(),
                            )
                            .ok()
                            .flatten()
                    };
                    let three = read(&|| {
                        pick(&all[..a])
                            .or_else(|| door(&all[a..b]))
                            .or_else(|| pick(&all[b..]))
                    });
                    assert_eq!(three, one, "{all:?} cut at {a} and {b}, at {}", T::NAME);
                    cases += 1;
                }
            }
        }
    }
    assert!(cases > 3000, "{cases}");
}

#[test]
fn three_picks_answer_and_record_as_one_ladder_at_f64() {
    answers_and_records_as_one_ladder::<f64>();
}

#[test]
fn three_picks_answer_and_record_as_one_ladder_at_interval() {
    answers_and_records_as_one_ladder::<Interval>();
}
