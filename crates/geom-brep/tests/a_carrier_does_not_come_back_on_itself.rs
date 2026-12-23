//! **A carrier does not come back to where it has been**, whatever its
//! edge's description proves of its surfaces (`retrace`): incidence on a
//! pair is true of a carrier that runs past a point, backs up and goes
//! on, and so is a tube of one that goes round a loop twice.
//!
//! The kinds here state no tube, a plane and a flat spline wall holding
//! the edge between them as an `OnPair`, crossing square or lying in one
//! plane; a chart image stated as a general curve; and a spline wall's
//! row, one wall's or two walls' shared. The closed
//! carriers run a circle, exactly, on a rational quartic.
//!
//! Red under:
//!
//! - the reading left out for a pair, for a stated general image, for a
//!   chart line, or for a shared row;
//! - a carrier refused for falling back at all (`0.9 ε`);
//! - a carrier's ends read as any two stretches (an honest full turn);
//! - a run past the carrier's start not read (`2 ε` past, and a second
//!   turn).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::test_support::hairpin::{hairpin, rounds};
use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::keys::SurfaceKey;
use geom_brep::pcurve_cache::Pcurve;
use geom_brep::ssi::OneArcRefusal;
use geom_brep::{
    CertifyError, CurveSelector, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, NurbsLane,
    PlaneNurbsRefusal, ReachBounds, SharedRow, Structural, SurfaceMiss, SurfacePair,
};
use geom_core::spline::KnotVector;
use geom_core::test_support::fixture_lever;
use geom_core::{Point2, Point3, Vec3};
use slotmap::SlotMap;

use crate::shared::tol::{band, eps};

/// The flat wall `[-2, 2]²` in `z = 0`, each parameter over `[0, 1]`.
fn wall() -> Surface<f64> {
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let p = |x, y| Point3::new(x, y, 0.0);
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(
            knots(),
            knots(),
            vec![p(-2.0, -2.0), p(-2.0, 2.0), p(2.0, -2.0), p(2.0, 2.0)],
            vec![1.0; 4],
        )
        .unwrap(),
    ))
}

fn plane(normal: Vec3<f64>, along: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), normal, along),
    }
}

/// The bowl `z = (x² + y² − 1)/4` over the same square, exactly: it
/// crosses the flat wall in the unit circle.
fn bowl() -> Surface<f64> {
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    // A coordinate and its square over `[-2, 2]`, as Bernstein values.
    let (at, square) = ([-2.0, 0.0, 2.0], [4.0, -4.0, 4.0]);
    let net = (0..9).map(|k| {
        let (i, j) = (k / 3, k % 3);
        Point3::new(at[i], at[j], 0.25 * (square[i] + square[j] - 1.0))
    });
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(knots(), knots(), net.collect(), vec![1.0; 9]).unwrap(),
    ))
}

/// The ways a carrier in `z = 0` is described here, the first three with
/// no tube round it: on
/// the wall and a plane crossing it square along `y = 0`, on the wall and
/// its own plane, and by its image in the wall's chart; and as the
/// section of the wall and the bowl, by a witness.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Crossing,
    Flush,
    Image,
    Section,
}

fn certify(kind: Kind, carrier: &NurbsCurve3<f64>) -> Result<(), CertifyError> {
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let wall = arena.insert(wall());
    let square = arena.insert(plane(y, x));
    let flush = arena.insert(plane(z, x));
    let bowl = arena.insert(bowl());
    let description = match kind {
        Kind::Section => EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(wall, bowl),
            selector: CurveSelector::Witness(carrier.eval(0.5)),
        },
        Kind::Crossing => EdgeDescriptionSpec::on_pair(SurfacePair::new(wall, square)),
        Kind::Flush => EdgeDescriptionSpec::on_pair(SurfacePair::new(wall, flush)),
        Kind::Image => {
            let share = |p: &Point3<f64>| Point2::new(0.25 * p.x + 0.5, 0.25 * p.y + 0.5);
            EdgeDescriptionSpec::Chart {
                surface: wall,
                image: Some(Pcurve::General(Arc::new(
                    NurbsCurve2::new(
                        carrier.knots_f64_interim().clone(),
                        carrier.control().iter().map(share).collect(),
                        carrier.weights_f64_interim().to_vec(),
                    )
                    .unwrap(),
                ))),
                wrap: false,
                declared: None,
            }
        }
    };
    let ends = (carrier.eval(0.0), carrier.eval(1.0));
    EdgeCurve::certify(
        EdgeCurveSpec {
            description,
            carrier: Curve3::Nurbs(Arc::new(carrier.clone())),
            param_start: 0.0,
            param_end: 1.0,
        },
        ends.0,
        ends.1,
        |k| arena.get(k).cloned().ok_or(SurfaceMiss::Stale),
        ReachBounds::exact(fixture_lever(1.0)),
        band(),
        NurbsLane::certified(),
    )
    .map(drop)
}

/// Whether the refusal is the carrier's coming back, past ε: the pair's
/// or the image's own, or the section's tube's.
fn comes_back(got: &Result<(), CertifyError>) -> bool {
    match got {
        Err(CertifyError::CarrierComesBack { by: Some(by) })
        | Err(CertifyError::PlaneNurbs(PlaneNurbsRefusal::TubeNotOneArc {
            cause: OneArcRefusal::ComesBack { by },
            ..
        })) => *by > eps(),
        _ => false,
    }
}

/// A straight carrier backing up between two stations or beside an end.
#[test]
fn an_edge_with_no_tube_refuses_a_carrier_that_backs_up() {
    let segment = (Point3::new(-0.5, 0.0, 0.0), Point3::new(0.5, 0.0, 0.0));
    for kind in [Kind::Crossing, Kind::Flush, Kind::Image] {
        // Toward `y` where the plane is the wall's, whose incidence holds
        // the width; within ε of the crossing plane as well.
        let side = Vec3::unit_y();
        for from in [0.0, 0.5, 0.875] {
            for back in [0.0, 0.9 * eps()] {
                let got = certify(kind, &hairpin(segment, side, 0.8 * eps(), back, from));
                assert!(got.is_ok(), "{kind:?}, {back:e} m at {from}: {got:?}");
            }
            for back in [2.0 * eps(), 0.05] {
                let got = certify(kind, &hairpin(segment, side, 0.8 * eps(), back, from));
                assert!(comes_back(&got), "{kind:?}, {back:e} m at {from}: {got:?}");
            }
        }
    }
}

/// `turn` radians of the circle of radius `r` about the origin in
/// `z = 0`, on arcs of `2π/12`.
fn turns(r: f64, turn: f64, arcs: usize) -> NurbsCurve3<f64> {
    rounds(
        Point3::origin(),
        (Vec3::unit_x(), Vec3::unit_y()),
        r,
        turn,
        arcs,
    )
}

/// One turn is an edge, run either way, and a tight one too; what runs
/// past its own start by more than ε is not, nor a second turn.
#[test]
fn a_closed_edge_runs_one_turn() {
    use core::f64::consts::TAU;
    for kind in [Kind::Flush, Kind::Image] {
        for r in [1.0, 1e-3] {
            for turn in [TAU, -TAU, 0.75 * TAU, TAU + 0.5 * eps() / r] {
                let got = certify(kind, &turns(r, turn, 12));
                assert!(got.is_ok(), "{kind:?}, radius {r}, {turn} rad: {got:?}");
            }
            for turn in [TAU + 2.0 * eps() / r, 1.25 * TAU, 2.0 * TAU, -2.0 * TAU] {
                let got = certify(kind, &turns(r, turn, 24));
                assert!(
                    comes_back(&got),
                    "{kind:?}, radius {r}, {turn} rad: {got:?}"
                );
            }
        }
    }
}

/// The same of the circle two spline charts cross in, where neither
/// chart's period would show a second turn, as their section.
#[test]
fn a_loop_on_two_charts_runs_one_turn() {
    use core::f64::consts::TAU;
    for turn in [TAU, -TAU] {
        let got = certify(Kind::Section, &turns(1.0, turn, 12));
        assert!(got.is_ok(), "{turn} rad: {got:?}");
    }
    for turn in [TAU + 2.0 * eps(), 2.0 * TAU] {
        let got = certify(Kind::Section, &turns(1.0, turn, 24));
        assert!(comes_back(&got), "{turn} rad: {got:?}");
    }
}

/// A row's image is held to the carrier parameter by parameter at one
/// rate, which leaves a carrier room to fall back by 2 ε between two of
/// them: along a chart line, and along two walls' shared row.
#[test]
fn an_edge_on_a_row_does_not_fall_back_within_its_images_band() {
    let p = |x, y, z| Point3::new(x, y, z);
    let turn = 0.1 * eps();
    // Both walls' rows run `y` on the carrier's own knots, which a row's
    // certificate asks of a spline carrier.
    let stations = [0.0, 0.5 - turn, 0.5 + turn, 1.0];
    let ends = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let run =
        || KnotVector::clamped(vec![0.0, 0.0, stations[1], stations[2], 1.0, 1.0], 1).unwrap();
    let patch = |ku, kv, control| {
        Surface::Nurbs(Arc::new(
            NurbsSurface::new(ku, kv, control, vec![1.0; 8]).unwrap(),
        ))
    };
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let across = [0.0, 1.0].iter();
    let flat = across.flat_map(|&x| stations.map(|y| p(x, y, 0.0)));
    let floor = arena.insert(patch(ends(), run(), flat.collect()));
    let rising = stations
        .iter()
        .flat_map(|&y| [p(1.0, y, 0.0), p(1.0, y, 1.0)]);
    let upright = arena.insert(patch(run(), ends(), rising.collect()));
    let image = |line| Pcurve::IsoLine {
        line,
        at0: 0.0,
        rate: 1.0,
    };
    let (column, row) = (
        image(geom_brep::ChartLine::column(1.0)),
        image(geom_brep::ChartLine::row(0.0)),
    );
    let pair = SurfacePair::new(floor, upright);
    let shared = SharedRow::new(pair, (floor, column), (upright, row.clone())).unwrap();
    for (kind, description) in [
        (
            "a chart line",
            EdgeDescriptionSpec::chart_image(upright, row),
        ),
        (
            "a shared row",
            EdgeDescriptionSpec::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::SharedRow(shared)),
            },
        ),
    ] {
        for back in [0.0, 0.8, 1.6] {
            // Along `x = 1`, ahead of its rate and then behind it by half
            // the fall, within a tenth of ε of parameter.
            let half = 0.5 * back * eps();
            let net = NurbsCurve3::new(
                run(),
                vec![
                    p(1.0, 0.0, 0.0),
                    p(1.0 - 0.2 * eps(), 0.5 + half, 0.0),
                    p(1.0 + 0.2 * eps(), 0.5 - half, 0.0),
                    p(1.0, 1.0, 0.0),
                ],
                vec![1.0; 4],
            )
            .unwrap();
            let spec = EdgeCurveSpec {
                description: description.clone(),
                carrier: Curve3::Nurbs(Arc::new(net)),
                param_start: 0.0,
                param_end: 1.0,
            };
            let got = EdgeCurve::certify(
                spec,
                p(1.0, 0.0, 0.0),
                p(1.0, 1.0, 0.0),
                |k| arena.get(k).cloned().ok_or(SurfaceMiss::Stale),
                ReachBounds::exact(fixture_lever(1.0)),
                band(),
                NurbsLane::certified(),
            )
            .map(drop);
            if back < 1.0 {
                assert!(got.is_ok(), "{kind}, falling back {back} ε: {got:?}");
            } else {
                assert!(comes_back(&got), "{kind}, falling back {back} ε: {got:?}");
            }
        }
    }
}
