//! A line placed by measured feet leaves its door only with its row's
//! certificate (`geom_brep::FittedLaneOf::admit_line`): one that holds at
//! the probe's three points and not between them passes to the next
//! candidate, and in the end to the general image, and one its
//! certificate does not decide passes on too. And picking in three
//! ladders answers, and probes, as one ladder over the same candidates.
//!
//! The fixture is the triangle lamina `(0, 0) → (1, 0) → (1, 1)` on a flat
//! chart `S(u, v) = (2u, g(v), 0)`, whose moving map
//! `g(v) = v + k·v(v − 1/4)(v − 1)` is the identity at `0`, `1/4` and `1`, the
//! probe's three stations, and `k/16` m off it at the middle. The edge
//! `(1, 0) → (1, 1)` lies on the interior column `u = 1/2`, which only the
//! two ends' feet place.

use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{ChartImage, ChartLine, Pcurve};
use geom_core::Names as _;
use geom_core::k_stats::{Verdict, detached, splice};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Interval, Point3, Real, Tol, UnitVec3};

use super::PcurveMintRead;
use crate::body::Body;
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::entity::HalfEdgeKey;
use crate::props::AtRestPolicy;

/// The triangle lamina `(0, 0) → corners[0] → corners[1]`, both its faces
/// on the spline chart `chart`, and the half of its second edge on the
/// seed face.
fn triangle_on<T: AtRestPolicy>(
    chart: Surface<T>,
    corners: [(f64, f64); 2],
) -> (Body<T>, HalfEdgeKey) {
    let tol = Tol::witness();
    let mut body = Body::<T>::new();
    let seed = body
        .mvfs(flat((0.0, 0.0)), geom_brep::FaceSense::ALONG)
        .unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: chart,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let first = body
        .mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            flat(corners[0]),
            tol,
        )
        .unwrap();
    let second = body
        .mev_line(
            MevSite::Fan {
                he1: first.he_minus,
                he2: first.he_minus,
            },
            flat(corners[1]),
            tol,
        )
        .unwrap();
    let back = body
        .find_half_edge(seed.face, second.vertex, first.vertex)
        .unwrap();
    body.mef_chord(
        MefSite::Chords {
            he1: back,
            he2: first.he_plus,
        },
        tol,
    )
    .unwrap();
    let half = body.get_edge(second.edge).unwrap().he_plus;
    (body, half)
}

/// A point of the plane `z = 0`.
fn flat<T: Real>((x, y): (f64, f64)) -> Point3<T> {
    Point3::new(T::from_f64(x), T::from_f64(y), T::zero())
}

/// The polynomial Bézier chart over the unit square with these poles in
/// the plane `z = 0`, by rows of constant `u`.
fn bezier_chart<T: AtRestPolicy>((du, dv): (usize, usize), poles: &[(f64, f64)]) -> Surface<T> {
    let knots = |degree: usize| {
        let ends = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
        Knots::from(KnotVector::clamped(ends, degree).unwrap()).fixture_at(Real::from_f64)
    };
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(
            knots(du),
            knots(dv),
            poles.iter().map(|&p| flat(p)).collect(),
            vec![Real::one(); poles.len()],
        )
        .unwrap(),
    ))
}

/// The lamina, and the half of its edge on the column `u = 1/2`: the
/// module's chart, its moving map `v + bend·v(v − 1/4)(v − 1)`.
fn on_a_bent_column<T: AtRestPolicy>(bend: f64) -> (Body<T>, HalfEdgeKey) {
    let bent = [0.0, 1.0 / 3.0 + bend / 12.0, 2.0 / 3.0 - bend / 4.0, 1.0];
    let poles: Vec<_> = [0.0, 2.0]
        .into_iter()
        .flat_map(|x| bent.map(|y| (x, y)))
        .collect();
    triangle_on(bezier_chart((1, 3), &poles), [(1.0, 0.0), (1.0, 1.0)])
}

/// **A stated map at a measured foot is read before the closed form's
/// columns.** The chart `S(u, v) = (u(2u − 1), v(1 + 2u), 0)` folds the
/// edge `x = 0`, `0 ≤ y ≤ 1` onto two of its columns: `u = 0` over the
/// whole `v` domain, which the closed form offers, and `u = 1/2` over its
/// lower half, which only the start's foot places and whose `v` map,
/// `t/2`, the edge's description states on its other face's chart. Either
/// holds the edge, so the order of the two picks is the answer: the
/// column the description's map names.
#[test]
fn a_stated_map_at_a_foot_leads_the_closed_form() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let folded = bezier_chart::<f64>(
        (2, 1),
        &[
            (0.0, 0.0),
            (0.0, 1.0),
            (-0.5, 0.0),
            (-0.5, 2.0),
            (1.0, 0.0),
            (1.0, 3.0),
        ],
    );
    let (mut body, half) = triangle_on(folded.clone(), [(0.0, 1.0), (0.5, 0.0)]);
    // The first edge is the one on the fold.
    let half = body.get_half_edge(half).unwrap().prev;
    let edge = body.get_half_edge(half).unwrap().edge;
    let other = body.get_edge(edge).unwrap().he_minus;
    let other = body.face_of_half_edge(other).unwrap();
    let double = bezier_chart((1, 1), &[(0.0, 0.0), (0.0, 2.0), (2.0, 0.0), (2.0, 2.0)]);
    let key = body
        .set_face_surface(
            other,
            FaceSurface::New {
                surface: double,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let (carrier, t0, t1) = super::half_edge_carrier(&body, half).unwrap();
    body.set_edge_curve(
        edge,
        geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Chart {
                surface: key,
                image: Some(Box::new(Pcurve::iso_column(0.0, (0.0, 0.5), (t0, t1)))),
                wrap: false,
                declared: None,
            },
            carrier: geom_brep::StatedCurve::new(carrier.clone()),
            param_start: t0,
            param_end: t1,
        },
        tol,
    )
    .unwrap();

    for (u, v) in [(0.0, (0.0, 1.0)), (0.5, (0.0, 0.5))] {
        let column = Pcurve::iso_column(u, v, (t0, t1));
        geom_brep::PcurveCache::certify(column, t0, t1, &carrier, &folded, band)
            .unwrap_or_else(|e| panic!("the column u = {u} holds the edge: {e:?}"));
    }
    let got = super::derived_pcurve_of(&body, half, band);
    let Ok(ChartImage::Certified(row)) = &got else {
        panic!("the stated map's column comes certified: {got:?}");
    };
    let &Pcurve::IsoLine { line, rate, .. } = row.pcurve() else {
        panic!("a column: {row:?}");
    };
    assert!((line.value - 0.5).abs() < 1e-9, "{line:?}");
    assert!((rate - 0.5).abs() < 1e-12, "{rate}");
}

/// **A line on its carrier only where it is probed is not the edge's
/// image.** The measured column passes the probe and is 1/16 m off the
/// edge at its middle, so its certificate refuses it and the derivation
/// goes on to the general image, certified, which is on the edge there.
/// The seam's dihedral then reads its witness on that image, and charges
/// it as the fit it is.
fn a_line_off_its_carrier_between_the_probed_points_gives_way<T: AtRestPolicy>() {
    let (body, half) = on_a_bent_column::<T>(1.0);
    let band = Band::linear(Tol::witness()).unwrap();
    let (carrier, t0, t1) = super::half_edge_carrier(&body, half).unwrap();
    let surface = super::half_edge_surface(&body, half).unwrap();
    let off = |pcurve: &Pcurve<T>, share: f64| {
        let t = t0 + (t1 - t0) * T::from_f64(share);
        let uv = pcurve.eval(t);
        carrier
            .eval(t)
            .distance(surface.eval(uv.x, uv.y))
            .middle()
            .unwrap()
    };
    // The column the two ends' feet measure, held in `T` here to read it.
    let column = Pcurve::iso_column(T::from_f64(0.5), (T::zero(), T::one()), (t0, t1));
    for probed in [0.0, 0.25, 1.0] {
        let miss = off(&column, probed);
        assert!(miss <= band.zero(), "the column at {probed}: {miss}");
    }
    assert!(
        (off(&column, 0.5) - 0.0625).abs() < 1e-6,
        "{}",
        off(&column, 0.5)
    );

    let got = super::derived_pcurve_of(&body, half, band);
    let Ok(ChartImage::Certified(row)) = &got else {
        panic!("the edge's image comes with its certificate: {got:?}");
    };
    assert!(matches!(row.pcurve(), Pcurve::Fitted(_)), "{row:?}");
    assert!(
        off(row.pcurve(), 0.5) <= band.zero(),
        "{}",
        off(row.pcurve(), 0.5)
    );

    let edge = body.get_half_edge(half).unwrap().edge;
    let curve = body.proven_edge(edge).certified().cloned().unwrap();
    let side = super::seam_face(&body, half, &surface, Some(&curve), band);
    let Some(geom_brep::SeamFace::Spline {
        chart,
        uv: (u, v),
        allowance: Some(_),
        ..
    }) = side.as_ref().map(|side| side.face())
    else {
        panic!("the seam's face is placed on the fit, with its allowance: {side:?}");
    };
    let read = chart
        .eval(*u, *v)
        .distance(carrier.eval(geom::mid_param(t0, t1)))
        .middle()
        .unwrap();
    assert!(read <= band.zero(), "{read}");
}

#[test]
fn a_line_off_its_carrier_between_the_probed_points_gives_way_at_f64() {
    a_line_off_its_carrier_between_the_probed_points_gives_way::<f64>();
}

#[test]
fn a_line_off_its_carrier_between_the_probed_points_gives_way_at_interval() {
    a_line_off_its_carrier_between_the_probed_points_gives_way::<Interval>();
}

/// **A line its certificate does not decide passes on, as one its probe
/// does not decide** (D3). The column bent so little that its miss is
/// under the band's zero everywhere while the certificate's bound on it,
/// the control hull's quarter of the bend, is in band: the probe takes
/// the line, its certificate refuses it in band, and the edge takes its
/// general image, which has a certificate of its own.
fn a_line_its_certificate_does_not_decide_passes_on<T: AtRestPolicy>() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (body, half) = on_a_bent_column::<T>(8.0 * band.zero());
    let (carrier, t0, t1) = super::half_edge_carrier(&body, half).unwrap();
    let surface = super::half_edge_surface(&body, half).unwrap();
    let column = || Pcurve::iso_column(T::from_f64(0.5), (T::zero(), T::one()), (t0, t1));
    let probed = geom_brep::probe_pick(
        PcurveMintRead::SeamColumn,
        &carrier,
        (t0, t1 - t0),
        &surface,
        band,
        [column()],
    );
    assert!(
        matches!(probed, Ok(Some(_))),
        "the probe takes it: {probed:?}"
    );
    let refused = geom_brep::PcurveCache::certify(column(), t0, t1, &carrier, &surface, band);
    let Err(geom_brep::PcurveCertifyError::Escalated { check, cause, .. }) = &refused else {
        panic!("its certificate does not decide: {refused:?}");
    };
    assert_eq!(
        (*check, cause.predicate),
        (
            geom_brep::PcurveCheck::Envelope,
            Some(geom_brep::EnvelopeRead::Envelope.erased())
        ),
        "{refused:?}"
    );

    let got = super::derived_pcurve_of(&body, half, band);
    let Ok(ChartImage::Certified(row)) = &got else {
        panic!("the edge's image comes with its certificate: {got:?}");
    };
    assert!(matches!(row.pcurve(), Pcurve::Fitted(_)), "{row:?}");
}

#[test]
fn a_line_its_certificate_does_not_decide_passes_on_at_f64() {
    a_line_its_certificate_does_not_decide_passes_on::<f64>();
}

#[test]
fn a_line_its_certificate_does_not_decide_passes_on_at_interval() {
    a_line_its_certificate_does_not_decide_passes_on::<Interval>();
}

/// The iso column at `x` on a unit flat chart under the line `x = 0`,
/// whose probe reads `|x|`; NaN poisons it.
fn answers_and_probes_as_one_ladder<T: AtRestPolicy>() {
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
    // The answer, and what the probe recorded: a measured line's record
    // holds its certificate's verdicts too.
    let read = |work: &dyn Fn() -> Option<Pcurve<T>>| -> (String, Vec<Verdict>, usize) {
        let (got, log) = detached(work);
        let recorded = log.recorded().clone();
        splice(log);
        let what = what.predicate();
        let probed = recorded
            .verdicts
            .into_iter()
            .filter(|v| v.predicate == what);
        (
            format!("{got:?}"),
            probed.collect(),
            recorded.escalations.len(),
        )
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
                            .map(|row| row.pcurve().clone())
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
fn three_picks_answer_and_probe_as_one_ladder_at_f64() {
    answers_and_probes_as_one_ladder::<f64>();
}

#[test]
fn three_picks_answer_and_probe_as_one_ladder_at_interval() {
    answers_and_probes_as_one_ladder::<Interval>();
}
