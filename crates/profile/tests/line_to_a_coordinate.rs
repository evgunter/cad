//! **`line_to` a written coordinate** (`AtX`, `AtY`): the leg runs along
//! the bound direction until one coordinate is the written one, and its
//! end keeps that coordinate (PATHS-DESIGN §2 "Legs"). Every distance near
//! a boundary is a multiple of the run's own ε, so each row means the same
//! on every tolerance leg, and every row reads both axes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;

use geom_core::tolerance::SESSION_BOX_DIAGONAL;
use geom_core::{Dual64, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules, Tol};
use profile::path::program::{Pen, pen};
use profile::path::{HasPos, NoAng, WithIncoming};
use profile::{
    ArcCarrierScalar, AtX, AtY, CoordinateAxis, CoordinateMissed, Gate, Open, PartialPath,
    PathError, Step,
};

test_utils::gated_to![
    "crates/profile/src/gate.rs",
    "crates/profile/src/path.rs",
    "crates/profile/src/path/program.rs",
];

const AXES: [CoordinateAxis; 2] = [CoordinateAxis::X, CoordinateAxis::Y];

fn tol() -> Tol {
    Tol::witness()
}

/// `(to, other)`, the coordinate a leg runs to first, as a pair `(x, y)`.
fn laid<T>(axis: CoordinateAxis, to: T, other: T) -> (T, T) {
    match axis {
        CoordinateAxis::X => (to, other),
        CoordinateAxis::Y => (other, to),
    }
}

/// `p`'s coordinates, the one a leg runs to first.
fn read<T: Real>(axis: CoordinateAxis, p: Point2<T>) -> (T, T) {
    laid(axis, p.x, p.y)
}

type LegEnd<T> = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;

/// A leg from `from` along `way` to `axis = at`, by the typed door.
fn leg<T: ArcCarrierScalar>(axis: CoordinateAxis, from: (T, T), way: (T, T), at: T) -> LegEnd<T> {
    let (x, y) = laid(axis, from.0, from.1);
    let (dx, dy) = laid(axis, way.0, way.1);
    let tip = Open.at(Point2::new(x, y)).toward(dx, dy, tol())?;
    match axis {
        CoordinateAxis::X => tip.line_to(AtX(at), tol()),
        CoordinateAxis::Y => tip.line_to(AtY(at), tol()),
    }
}

/// Where the pen stands after a leg, the coordinate it ran to first.
fn end<T: ArcCarrierScalar>(axis: CoordinateAxis, leg: LegEnd<T>) -> (T, T) {
    let tip = leg.expect("the leg is drawn");
    let Ok(Some(Pen { at, .. })) = pen(tip.recorded(), None, tol()) else {
        panic!("a leg end has a pen")
    };
    read(axis, at)
}

/// **The end has the coordinate that was written, bit for bit**, where the
/// stride along the heading lands beside it, and the other coordinate is
/// the heading's. *Breaks if* the end is the stride's alone.
#[test]
fn the_end_keeps_the_written_coordinate() {
    for axis in AXES {
        let mut beside = 0;
        for k in 1..60 {
            let (from, way, at) = (
                (0.1, -0.7 / f64::from(k)),
                (3.0, 0.7 * f64::from(k)),
                0.1 + 0.31 * f64::from(k),
            );
            let got = end(axis, leg(axis, from, way, at));
            assert_eq!(got.0.to_bits(), at.to_bits(), "{axis} = {at}");
            let other = from.1 + (at - from.0) * way.1 / way.0;
            assert!((got.1 - other).abs() <= 1e-14 * other.abs().max(1.0));
            // The same extent as a length: where the stride alone lands.
            let len = (at - from.0) * way.0.hypot(way.1) / way.0;
            let ((x, y), (dx, dy)) = (laid(axis, from.0, from.1), laid(axis, way.0, way.1));
            let by_length = Open
                .at(Point2::new(x, y))
                .toward(dx, dy, tol())
                .unwrap()
                .line(len, tol());
            beside += usize::from(end(axis, by_length).0.to_bits() != at.to_bits());
        }
        assert!(beside > 0, "{axis}: a length lands beside some coordinate");
    }
}

/// **A leg after another leaves from the written number**: down a spike
/// hundreds of metres high to a written height, then along a nearly level
/// heading. The second leg ends where the written numbers put it, within
/// ε, though the heading magnifies what its departure is off by. *Breaks
/// if* the first end's coordinate is the one computed down the spike.
#[test]
fn the_next_leg_leaves_from_the_written_coordinate() {
    // One metre on, a rise that no tolerance leg reads as none.
    let (y1, slope) = (1.0e-3, 5.0e-7_f64.max(2.0 * tol().k() * tol().eps()));
    for up in [74.0, 501.37, 740.0] {
        let rise = slope;
        let first = Open
            .at(Point2::new(0.0, 0.0))
            .toward(0.6, 0.8, tol())
            .unwrap()
            .line(up, tol())
            .unwrap()
            .toward(0.3, -1.0, tol())
            .unwrap()
            .line_to(AtY(y1), tol())
            .unwrap();
        let before = end(CoordinateAxis::X, Ok(first.clone()));
        let after = end(
            CoordinateAxis::X,
            first
                .toward(1.0, slope, tol())
                .unwrap()
                .line_to(AtY(y1 + rise), tol()),
        );
        let run = ((y1 + rise) - y1) / slope;
        let off = after.0 - (before.0 + run);
        assert!(off.abs() <= tol().eps(), "after {up} m: {off:e} m off");
    }
}

/// **A nearly level heading reaches the coordinate wherever it meets it in
/// the box**, and is refused as past it only from beyond the box's
/// diagonal, whatever its slope. Between the two the reading is undecided,
/// by its own gate. The heading covers of the coordinate, over the
/// diagonal, exactly what the bracket asks for.
#[test]
fn a_heading_reaches_as_far_as_the_box() {
    let (eps, k) = (tol().eps(), tol().k());
    // How far the coordinate stands from the departure, and the heading's
    // rate across it that meets it `over` past the diagonal's cover.
    let gap = 0.01;
    let aimed = |axis, over: f64, side: f64| {
        let rate = (gap - over) / SESSION_BOX_DIAGONAL;
        let along = (1.0 - rate * rate).sqrt();
        leg(axis, (0.0, 0.0), (side * rate, along), side * gap)
    };
    for axis in AXES {
        for side in [1.0, -1.0] {
            let got = end(axis, aimed(axis, 0.0, side));
            assert_eq!(got.0.to_bits(), (side * gap).to_bits());
            assert!((got.1 / SESSION_BOX_DIAGONAL - 1.0).abs() < 1e-9, "{got:?}");
            match aimed(axis, 0.5 * (1.0 + k) * eps, side) {
                Err(PathError::Escalated { gate, .. }) => {
                    assert_eq!(gate, Gate::PathCoordinatePastTheBox, "{axis}");
                }
                other => panic!("{axis}, in the band: {:?}", other.map(|_| ())),
            }
            missed(
                axis,
                aimed(axis, 3.0 * k * eps, side),
                CoordinateMissed::PastTheBox,
            );
        }
    }
}

/// **A coordinate that lies outside the box is refused as that**, and not
/// as the heading's: 5000 m written for 5000 mm, with the heading straight
/// at it or leaning, is to be placed nearer or modelled smaller. A heading
/// that points nearly along a coordinate in the box is still to be turned.
#[test]
fn a_coordinate_outside_the_box_is_not_the_headings_to_reach() {
    let said = |axis, way, at| {
        let refused = leg(axis, (0.0, 0.0), way, at).map(|_| ()).unwrap_err();
        refused.to_string()
    };
    for axis in AXES {
        for way in [(1.0, 0.0), (1.0, 1.0), (1.0, 1.0e6)] {
            missed(
                axis,
                leg(axis, (0.0, 0.0), way, 5000.0),
                CoordinateMissed::OutsideTheBox,
            );
            let said = said(axis, way, 5000.0);
            assert!(
                said.contains("lies outside the session box")
                    && said.ends_with("place the geometry nearer the origin, or model it smaller"),
                "{said}"
            );
        }
        let shallow = said(axis, (1.0, 1.0e6), 1.0);
        assert!(
            shallow.ends_with("turn the heading toward the coordinate"),
            "{shallow}"
        );
    }
}

/// `leg` is refused as not reaching its coordinate, in this way.
fn missed(axis: CoordinateAxis, leg: LegEnd<f64>, want: CoordinateMissed) {
    match leg {
        Err(PathError::CoordinateUnreached {
            axis: at, missed, ..
        }) => {
            assert_eq!((at, missed), (axis, want));
        }
        other => panic!("{axis}, {want:?}: {:?}", other.map(|_| ())),
    }
}

/// **A heading that does not meet the coordinate says where it does**:
/// level with it, nowhere; away from it, behind, and that also where it is
/// undecided whether the place behind is in the box.
#[test]
fn a_heading_away_from_the_coordinate_is_refused() {
    let (eps, k) = (tol().eps(), tol().k());
    let gap = 0.01;
    let rate = (gap - 0.5 * (1.0 + k) * eps) / SESSION_BOX_DIAGONAL;
    for axis in AXES {
        for side in [1.0, -1.0] {
            let to = |way| leg(axis, (0.0, 0.0), way, side * gap);
            missed(axis, to((0.0, 1.0)), CoordinateMissed::PastTheBox);
            missed(axis, to((-side, 1.0)), CoordinateMissed::Behind);
            missed(axis, to((-side * rate, 1.0)), CoordinateMissed::Behind);
        }
    }
}

/// **A leg that starts on the coordinate has no length**, whatever its
/// heading; within the band of it the reading is undecided, by the gap's
/// own gate; past the band the leg is drawn.
#[test]
fn a_leg_that_starts_on_its_coordinate_is_refused() {
    let (eps, k) = (tol().eps(), tol().k());
    for axis in AXES {
        for way in [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            for off in [0.0, 0.5 * eps, -0.5 * eps] {
                match leg(axis, (0.0, 0.0), way, off) {
                    Err(PathError::CoordinateAtDeparture { axis: at, .. }) => {
                        assert_eq!(at, axis);
                    }
                    other => panic!("{axis}, {off:e} off: {:?}", other.map(|_| ())),
                }
            }
            match leg(axis, (0.0, 0.0), way, 0.5 * (1.0 + k) * eps) {
                Err(PathError::Escalated { gate, .. }) => {
                    assert_eq!(gate, Gate::PathCoordinateGap, "{axis}");
                }
                other => panic!("{axis}, in the band: {:?}", other.map(|_| ())),
            }
        }
        let at = 3.0 * k * eps;
        assert_eq!(end(axis, leg(axis, (0.0, 0.0), (1.0, 1.0), at)).0, at);
    }
}

/// **The leg goes on along a run, and a corner is read over it**, as
/// `line(len)`'s is: after `.tangent()` the joint is declared, and after a
/// quarter turn it is a corner.
#[test]
fn a_leg_to_a_coordinate_is_the_lengths_leg() {
    let east = || {
        Open.at(Point2::new(0.0, 0.0))
            .line_to(Point2::new(1.0, 0.0), tol())
            .unwrap()
    };
    let home = |tip: LegEnd<f64>| {
        let tip = tip.unwrap().line_to(Point2::new(0.0, 3.0), tol()).unwrap();
        format!("{:?}", tip.line_to(profile::Start, tol()).unwrap().loop_)
    };
    assert_eq!(
        home(east().tangent().line_to(AtX(3.0), tol())),
        home(east().tangent().line(2.0, tol())),
    );
    assert_eq!(
        home(
            east()
                .toward(0.0, 1.0, tol())
                .unwrap()
                .line_to(AtY(2.0), tol())
        ),
        home(east().toward(0.0, 1.0, tol()).unwrap().line(2.0, tol())),
    );
    let turned = || east().turn(FRAC_PI_2, tol()).unwrap();
    let up = end(CoordinateAxis::Y, turned().line_to(AtY(2.0), tol()));
    assert_eq!(up.0, 2.0);
}

/// **The typed door records the step that replays it.**
#[test]
fn the_door_records_its_own_step() {
    for axis in AXES {
        let tip = leg(axis, (0.0, 0.0), (1.0, 2.0), 0.7).unwrap();
        let Some(&Step::LineToCoordinate { axis: got, at }) = tip.recorded().last() else {
            panic!("{:?}", tip.recorded())
        };
        assert_eq!((got, at), (axis, 0.7));
    }
}

/// **At `Sym` the end's coordinate is the written one's own expression**,
/// and not a sum that equals it. *Breaks if* the end's coordinate is the
/// stride's.
#[test]
fn a_symbolic_end_is_the_written_coordinates_own_expression() {
    type S = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let param = |name: &str, c: f64| -> S {
        let h = tol().eps() / 64.0;
        Sym::param(
            ParamSymbol::new(test_utils::symbol_id(name)),
            Interval::from_bounds(c - h, c + h),
        )
    };
    geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        for axis in AXES {
            let lit = |x: f64| <S as Real>::from_f64(x);
            let from = (param("p", 0.25), param("q", -0.5));
            let at = param("c", 2.0);
            let got = end(axis, leg(axis, from, (lit(3.0), lit(1.0)), at));
            assert_eq!(got.0.node(), at.node(), "{axis}");
            assert_ne!(got.1.node(), at.node(), "{axis}: the other coordinate");
        }
    });
}

/// **At `Dual` the end's coordinate moves as the written one does**: by 1
/// for `c` itself, and by 0 for the departure and the heading, which move
/// the other coordinate. *Breaks if* the coordinate is re-stated at the
/// value alone, which drops the first, or is the stride's, whose tangents
/// only cancel to rounding.
#[test]
fn a_dual_end_moves_as_the_written_coordinate_does() {
    let still = Dual64::from_f64;
    for axis in AXES {
        let run = |seed: usize| {
            let v = |i: usize, x: f64| {
                if i == seed {
                    Dual64::variable(x)
                } else {
                    still(x)
                }
            };
            let got = end(
                axis,
                leg(
                    axis,
                    (v(0, 0.1), v(1, -0.7)),
                    (v(2, 3.0), v(3, 0.7)),
                    v(4, 2.3),
                ),
            );
            (got.0.value, got.0.deriv, got.1.deriv)
        };
        for (seed, what) in ["the departure's own", "the departure's other", "dx", "dy"]
            .into_iter()
            .enumerate()
        {
            let (value, deriv, other) = run(seed);
            assert_eq!((value, deriv), (2.3, 0.0), "{axis}, for {what}");
            assert!(other != 0.0, "{axis}, for {what}: the other end moves");
        }
        let (value, deriv, other) = run(4);
        assert_eq!((value, deriv), (2.3, 1.0), "{axis}, for the coordinate");
        assert!((other - 0.7 / 3.0).abs() < 1e-14, "{axis}: {other}");
    }
}
