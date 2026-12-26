//! **The sphere parse's span decide against certification AS RUN BY
//! `Body::mev`** (issue 1601): on the same `(t0, t1)`, rung by rung
//! around both band edges, the Euler door's verdict on the edge and
//! the parse's verdict on the hand-built loop agree — admit, escalate
//! (`ParamSpan` / `geom_brep::MeridianRead::SpanWinding` at the branch door,
//! `geom_brep::SphereFaceRead::ArcSpanWinding` on the flux lane) and refuse
//! (`StatedInterval` / `SpanUncertified` or `SphereLoop`) land on the
//! same rungs, save that a headroom wholly negative in band, which the
//! parse escalates, the door refuses as its caller's interval past a
//! full turn (`StatedInterval` carrying the in-band verdict); so
//! a span a certified door hands the parse is never refused there and
//! a span it refuses never gets an answer.
//!
//! Every offset is derived from the run's own `Band`: this file is on
//! CI's `eps ∈ {default, 1e-6, 1e-12}` matrix.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::EdgeCurveSpec;
use geom_brep::certify::{CertCheck, CertifyError};
use geom_brep::props::{LoopEdge, PropsError, curved_face, require_one_chart_branch};
use geom_core::Tol;
use geom_core::{Band, Point3, Vec3};
use topo::construction::Construct;
use topo::construction::{FaceSurface, MevSite};
use topo::{Body, EulerOpError};

const PI: f64 = core::f64::consts::PI;
const TAU: f64 = core::f64::consts::TAU;
/// The sphere under every row: R = 10 mm about +Z at the origin.
const RS: f64 = 0.010;
/// The branch door's winding decide.
const NAME: geom_core::Predicate = geom_brep::MeridianRead::SpanWinding.erased();
/// The flux lane's winding decide, asked of every arc.
const ARC_NAME: geom_core::Predicate = geom_brep::SphereFaceRead::ArcSpanWinding.erased();

fn sphere() -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(RS, geom_core::Tol::witness()),
    }
}
/// The meridian great circle in the xz plane:
/// `P(t) = (R cos t, 0, R sin t)`.
fn meridian() -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        geom_core::Size::fixture(RS),
        Vec3::new(1.0, 0.0, 0.0),
    )
}

/// One verdict on one span, read by name at either door.
#[derive(Debug, PartialEq)]
enum Disp {
    Admit,
    Escalate,
    Refuse,
    /// The door's refusal of an in-band reading on the refused side.
    RefuseInBand,
    Other(String),
}

/// Certification through the Euler door: a lone `mev` on a sphere face
/// carrying the arc `[t0, t1]` of the meridian.
fn mev_disp(t0: f64, t1: f64) -> Disp {
    let tol = Tol::witness();
    let c = meridian();
    let a = c.eval(t0);
    let b = c.eval(t1);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: sphere(),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let r = body.mev(
        MevSite::Lone {
            r#loop: seed.r#loop,
        },
        b,
        EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(c), t0, t1).unwrap(),
        tol,
    );
    match r {
        Ok(_) => Disp::Admit,
        Err(EulerOpError::DescriptionUncertified {
            error:
                CertifyError::StatedInterval {
                    refused: geom_brep::StatedSpan::Winding(reading),
                },
            ..
        }) => match reading {
            geom_brep::WindingReading::InBand(_) => Disp::RefuseInBand,
            geom_brep::WindingReading::Exceeded => Disp::Refuse,
        },
        Err(EulerOpError::DescriptionUncertified {
            error:
                CertifyError::Escalated {
                    check: CertCheck::ParamWinding,
                    ..
                },
            ..
        }) => Disp::Escalate,
        Err(e) => Disp::Other(format!("{e:?}")),
    }
}
/// The parse's disposition of the span. A pair of one great circle run
/// twice that passes every span decision is refused after them, at its
/// junctions (`geom_brep::SphereFaceRead::LoopCusp`, a census Zero): its span was
/// admitted.
fn parse_disp<V: core::fmt::Debug>(r: &Result<V, PropsError>) -> Disp {
    match r {
        Ok(_) => Disp::Admit,
        Err(PropsError::SphereLoop { what })
            if *what == geom_brep::SphereFaceRead::LoopCusp.key() =>
        {
            Disp::Admit
        }
        Err(PropsError::Escalated { cause, .. })
            if cause.predicate == Some(geom_brep::SphereFaceRead::LoopCusp.erased()) =>
        {
            Disp::Admit
        }
        Err(PropsError::Escalated { cause, .. })
            if cause.predicate == Some(NAME) || cause.predicate == Some(ARC_NAME) =>
        {
            Disp::Escalate
        }
        Err(PropsError::SpanUncertified { what })
            if *what == geom_brep::MeridianRead::SpanWinding.key() =>
        {
            Disp::Refuse
        }
        Err(PropsError::SphereLoop { what })
            if *what == geom_brep::SphereFaceRead::ArcSpanWinding.key() =>
        {
            Disp::Refuse
        }
        Err(e) => Disp::Other(format!("{e:?}")),
    }
}

/// **`mev`'s certification and the parse agree rung by rung.** Spans
/// `τ + η` for `η` at `0`, inside the coincidence band, at `zero/R`
/// and `escalate/R` and `±k·ulp(τ)` around each, through the
/// ambiguity band and far past it. The flux lane's verdict is
/// certification's; the branch door's is certification's too, except
/// that on an admitted span it answers its own question — the arc
/// contains a pole (`NotOneChartBranch`).
#[test]
fn mev_certification_and_the_parse_agree_rung_by_rung() {
    let bd = Band::linear(Tol::witness()).unwrap();
    let z = bd.zero() / RS;
    let e = bd.escalate() / RS;
    let ulp = f64::EPSILON * TAU;
    let mut etas = vec![
        0.0,
        0.5 * z,
        0.99 * z,
        z,
        1.01 * z,
        0.5 * (z + e),
        0.99 * e,
        e,
        1.01 * e,
        10.0 * e,
        PI,
    ];
    for k in 1..=4 {
        for &edge in &[z, e] {
            etas.push(edge - f64::from(k) * ulp);
            etas.push(edge + f64::from(k) * ulp);
        }
    }
    let mut mismatches = Vec::new();
    for &eta in &etas {
        let t0 = 0.3;
        let t1 = t0 + TAU + eta;
        let cert = mev_disp(t0, t1);
        let edges = vec![
            LoopEdge::hand_built(meridian(), t0, t1, true, 0, 1),
            LoopEdge::hand_built(meridian(), t1, t0 + 4.0 * PI, true, 1, 0),
        ];
        let flux = parse_disp(&curved_face(
            &sphere(),
            &edges,
            geom_brep::FaceSense::ALONG,
            bd,
        ));
        let door = parse_disp(&require_one_chart_branch(&sphere(), &edges, bd));
        let agrees = |parse: &Disp| match (&cert, parse) {
            (Disp::RefuseInBand, Disp::Escalate) => true,
            (c, p) => c == p,
        };
        let door_agrees = match (&cert, &door) {
            (Disp::Admit, Disp::Other(s)) => s.contains("NotOneChartBranch"),
            _ => agrees(&door),
        };
        if !agrees(&flux) || !door_agrees {
            mismatches.push(format!(
                "eta/z={:.9}: mev {cert:?}, flux lane {flux:?}, branch door {door:?}",
                eta / z
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} rungs:\n{}",
        etas.len(),
        mismatches.join("\n")
    );
}
