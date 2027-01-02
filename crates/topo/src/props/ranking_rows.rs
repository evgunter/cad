//! **What a question waits on, and in what order it is bought**
//! ([`Waits`], [`widest_first`]), and what a face keeps of each round.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use geom_core::Point3;

/// A face read whole: its flux about zero `flux` wide, its area `area`, a next
/// round that takes half of either's width off for `cost`, and its stop.
fn run(flux: f64, area: (f64, f64), cost: usize, stop: LaneStop) -> FaceRun<f64> {
    FaceRun {
        face: FaceKey::null(),
        contribution: FaceFlux::Quadrature {
            flux: Interval::from_bounds(-0.5 * flux, 0.5 * flux),
            area: Interval::from_bounds(area.0, area.1),
        },
        state: FaceState::Quad {
            taken: 0,
            area_taken: 0,
            ran: 0,
            stop: FaceStop::Lane(stop),
            work: FaceWork {
                reading: 1,
                spent: 1,
                next_cost: cost,
                removable: 0.5 * flux,
                area_removable: 0.5 * (area.1 - area.0),
            },
            held: None,
        },
        about: ReadAbout::Shell(Point3::origin()),
    }
}

/// **A resolution waits on the flux, and on the area's least end alone.** Of a
/// flux 3 wide over an area in `[1, 3]`, the length is 1 as it stands, a half at
/// the area's middle and nothing less than a third. Where the middle would not
/// meet it the flux comes first. Where it would, a unit of either is worth what
/// it takes off the length, and the area's greatest end nothing. Where no area
/// is shown positive, or something has no bound yet, the area is waited on too.
///
/// Red where the area's worth is left out, where its greatest end is given any,
/// and where the flux is not put first.
#[test]
fn a_resolution_waits_on_the_least_area() {
    let waits = |flux, area, len| resolution_waits(&[run(flux, area, 1, LaneStop::Refinable)], len);
    let weighed = |flux_first| {
        Some(Waits {
            flux: 1.0,
            least: 3.0,
            most: 0.0,
            flux_first,
            of: None,
        })
    };
    let near = |got: Option<Waits>, want: Option<Waits>| {
        let (got, want) = (got.expect("unmet"), want.expect("a row"));
        assert!((got.least - want.least).abs() < 1e-9, "{got:?}");
        assert_eq!(
            Waits {
                least: want.least,
                ..got
            },
            want
        );
    };
    assert_eq!(waits(3.0, (1.0, 3.0), 1.001), None, "met");
    near(waits(3.0, (1.0, 3.0), 0.6), weighed(false));
    near(waits(3.0, (1.0, 3.0), 0.4), weighed(true));
    let of_area = waits(3.0, (0.0, 3.0), 0.4).expect("no area is positive");
    assert_eq!((of_area.flux, of_area.least, of_area.most), (0.0, 1.0, 0.0));
    let all = waits(3.0, (1.0, f64::INFINITY), 0.4).expect("no bound");
    assert_eq!((all.flux, all.least, all.most), (1.0, 1.0, 1.0));
    assert!(!all.flux_first);
}

/// **A claim waits on what it is read off**: a third of the flux, and ε of the
/// area at either end. While it may be settled the flux comes first where the
/// claim would be open at the least area too. Once it is undetermined nothing
/// comes first: what the refusal tells is as wide as all of it together.
///
/// Red where an undetermined claim asks for its flux alone, and where one yet
/// to be settled puts nothing first.
#[test]
fn a_claim_waits_on_all_that_it_is_read_off() {
    let claim = Claim::of(Settle::AtMost {
        bound: Interval::from_f64(1.0),
        tolerance: Interval::zero(),
        name: geom_core::test_support::StandIn::Reading.erased(),
    })
    .expect("a claim");
    let end = |x: f64| ClaimEnd::new(Interval::from_f64(x), 0.0);
    let round = |hi: f64, change: f64, least_change: f64| {
        let read = ClaimReading {
            lo: end(0.0),
            hi: end(hi),
            change,
            least_change,
        };
        ClaimRound {
            step: claim.step(read),
            read,
            area: Interval::from_bounds(1.0, 1e9),
        }
    };
    // Settled but for the area; open at any area; and the same told.
    for (hi, undetermined, first) in [
        (0.5, false, false),
        (1.5, false, true),
        (0.5, true, false),
        (1.5, true, false),
    ] {
        let round = round(hi, 10.0, 0.1);
        assert!(matches!(round.step, settle::Step::Open(_)), "a fixture");
        let waits = round.waits(claim, undetermined, 0.25);
        assert_eq!(
            waits,
            Waits {
                flux: 1.0 / 3.0,
                least: 0.25,
                most: 0.25,
                flux_first: first,
                of: None,
            },
            "to {hi}, undetermined {undetermined}"
        );
    }
}

/// **What comes first is bought first, and the rest where none of it can be.**
/// A dear flux beside a cheap area that is worth far more for its work: the
/// flux alone while it is put first, the area where the flux is at its floor or
/// its round does not fit, and the area by its worth where nothing is first.
///
/// Red where a flux that no longer fits ends the walk beside an area that does.
#[test]
fn the_area_is_bought_where_no_flux_can_be() {
    let waits = |flux_first| Waits {
        flux: 1.0,
        least: 1.0,
        most: 0.0,
        flux_first,
        of: None,
    };
    let bought = |flux_stop, left, waits| {
        let runs = [
            run(1.0, (1.0, 1.0), 1000, flux_stop),
            run(0.0, (1.0, 3.0), 1, LaneStop::Floor),
        ];
        let spend = Spend {
            budget: left,
            spent: 0,
        };
        let (units, _) = widest_first(&runs, spend, waits);
        units.iter().map(|unit| unit.slot).collect::<Vec<_>>()
    };
    assert_eq!(bought(LaneStop::Refinable, 5000, waits(true)), [0]);
    assert_eq!(bought(LaneStop::Refinable, 5000, waits(false)), [1]);
    assert_eq!(
        bought(LaneStop::Floor, 5000, waits(true)),
        [1],
        "at its floor"
    );
    assert_eq!(
        bought(LaneStop::Refinable, 999, waits(true)),
        [1],
        "too dear"
    );
}

/// **A face keeps its narrowest area, and the round that it was read at**,
/// apart from its narrowest flux and that one's.
///
/// Red where a round's area is taken with its flux.
#[test]
fn a_face_keeps_its_narrowest_area_apart_from_its_flux() {
    let round = |ran: usize, flux: f64, area: (f64, f64)| {
        let mut run = run(flux, area, 4, LaneStop::Refinable);
        if let FaceState::Quad {
            taken,
            area_taken,
            ran: at,
            ..
        } = &mut run.state
        {
            (*taken, *area_taken, *at) = (ran, ran, ran);
        }
        run
    };
    let mut face = round(0, 4.0, (1.0, 2.0));
    face.advance(Ok(round(1, 3.0, (1.0, 1.5))));
    face.advance(Ok(round(2, 2.0, (1.0, 1.75))));
    face.advance(Ok(round(3, 2.5, (1.0, 1.6))));
    let FaceState::Quad {
        taken,
        area_taken,
        ran,
        ..
    } = face.state
    else {
        panic!("read whole")
    };
    assert_eq!((taken, area_taken, ran), (2, 1, 3));
    let (flux, area) = face.contribution.enclosure().expect("a quadrature");
    assert!((across(flux) - 2.0).abs() < 1e-12 && (across(area) - 0.5).abs() < 1e-12);
}

/// The flat unit square as the walk reads it first: its flux exact, and its
/// area in blocks.
fn flat_square() -> FaceRun<f64> {
    use geom_brep::props::quad::{CellRounds, PatchNet, nurbs_patch_face_cells};
    use geom_core::spline::KnotVector;
    let side = KnotVector::bezier(1, (0.0, 1.0)).expect("a side");
    let at = Interval::from_f64;
    let square =
        [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)].map(|(x, y)| [at(x), at(y), at(0.0)]);
    let net = PatchNet::new(&side, &side, &square, &[1.0; 4]).expect("a net");
    let band = Band::linear(Tol::witness()).expect("a band");
    let read = nurbs_patch_face_cells::<f64>(
        &net,
        (0.0, 1.0, 0.0, 1.0),
        4.0,
        0.0,
        band,
        CellRounds::Every(0),
    )
    .expect("a flat square");
    let cells = FaceCells::of(read);
    FaceRun {
        face: FaceKey::null(),
        contribution: cells.contribution(None),
        state: FaceState::Cells(Box::new(cells)),
        about: ReadAbout::Shell(Point3::origin()),
    }
}

/// **A face that has moved is not read on from the area it held**: that is of
/// the numbers it stored before.
///
/// Red where a rigid motion leaves the area it holds as it is.
#[test]
fn a_moved_faces_area_is_read_afresh() {
    let face = flat_square();
    assert!(face.area().expect("an area").is_current());
    assert!(!face.reread().area().expect("an area").is_current());
}

/// **What a first reading spends holds the area it reads**, as the unit that a
/// budget is a multiple of does: a face whose flux costs nothing and whose area
/// does.
///
/// Red where either leaves the area out.
#[test]
fn a_first_reading_is_charged_the_area_it_reads() {
    let face = flat_square();
    let area = face.area().expect("an area").spent();
    assert!(area > 0, "fixture: an area costs something");
    assert_eq!((face.reading(), face.spent()), (area, area));
}

/// **What no budget refuses is allowed as it is spent.** A reading whose unit is
/// 100 and whose rings took 250 more: a budget of 3 readings leaves two to
/// refine with, one of 1 none, and a fixed 40 leaves 40, as they would with no
/// ring.
///
/// Red where the rings' rounds are spent out of the budget, and where they are
/// multiplied with the unit.
#[test]
fn a_rings_rounds_leave_a_budget_what_it_was() {
    for spent in [100, 350] {
        let left = |budget| Spend::opened(budget, 100, spent).expect("a budget").left();
        assert_eq!(left(Budget::readings(3.0)), 200, "{spent} spent");
        assert_eq!(left(Budget::readings(1.0)), 0, "{spent} spent");
        assert_eq!(left(Budget::work(40)), 40, "{spent} spent");
    }
}

/// **A face read again is read at the round its area was kept from**, where
/// that is not its flux's. A barrel's flat cap, whose rim is a rational spline
/// and whose lane reads its area with each round's flux: a run that keeps round
/// 2's flux and round 0's area is derived again as both.
///
/// Red where the area is taken off the flux's round.
#[test]
fn an_area_is_derived_again_at_its_own_round() {
    use crate::test_support::{barrel, barrel_solid_windowed};
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("a band");
    let wall = barrel(1.0, 0.0);
    let (axis, window) = (geom_brep::ChartAxis::V, ((1.1, 1.2), (0.3, 0.7)));
    let body = barrel_solid_windowed(&wall, axis, (0.3, 0.95), window, tol);
    let lane = QuadLane::<f64>::certified();
    let hook = round_hook::<f64>(Some(lane));
    let faces = crate::query::all_faces(&body);
    let refs = References::of(&body, faces.iter().copied(), band, Some(lane), None);
    let run = faces
        .iter()
        .map(|&face| {
            let first = FaceRead::Window(RoundWindow::at(2));
            face_flux(&body, face, band, &hook, tol, first, &refs, None).expect("it measures")
        })
        .find(|run| matches!(run.state, FaceState::Quad { held: None, .. }))
        .expect("fixture: a cap whose lane reads it whole");
    let derived = |flux_at: usize, area_at: usize| {
        let mut run = run.clone();
        let FaceState::Quad {
            taken, area_taken, ..
        } = &mut run.state
        else {
            panic!("read whole")
        };
        (*taken, *area_taken) = (flux_at, area_at);
        let read = rederive_faces(&body, band, tol, lane, &[run], true).expect("it is read again");
        [read.volume, read.area].map(|x| (certified_lo(x), certified_hi(x)))
    };
    let (coarse, fine) = (derived(0, 0), derived(2, 2));
    assert_ne!(coarse[1], fine[1], "fixture: rounds read other areas");
    assert_eq!(derived(2, 0), [fine[0], coarse[1]]);
}
