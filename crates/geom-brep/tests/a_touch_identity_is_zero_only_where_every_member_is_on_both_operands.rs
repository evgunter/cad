//! **The touch's identity decides `Zero` only where every member's
//! carrier is on both operands** (C7's touch at a parameter-family
//! scalar, `edge_nurbs::tangent_touch_limb`). One fixture, a line along
//! `z` between the plane `y = yp` and a unit cylinder about `z`, its
//! data written in one boxed parameter `p` by each row of a table, built
//! once at `Sym<Interval>` over the box and once at `f64` at members of
//! it. Where the touch at `Sym<Interval>` decides `Zero`, every sampled
//! member's data is a real number and its line is within the band of
//! both surfaces.
//!
//! The rows whose data has no real value at some member (`√p` over a box
//! astride zero, `p/p` at zero) or is off a surface at some member
//! (`|p| − p`) each spell a datum whose form the tier reduces to the on
//! value, so a touch that read the identity past its enclosing net would
//! decide them `Zero`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_core::{Decide, Interval, ParamSymbol, Point3, Real, Sym, SymBudget, SymRules, Vec3};

/// What a row writes in `p`: the line's foot `(x0, y0)`, the plane's
/// height `yp`, and the cylinder's centre `(cx, cy)`; its radius is one.
struct Data<T> {
    x0: T,
    y0: T,
    yp: T,
    cx: T,
    cy: T,
}

/// The fixture's carrier and operands from `data`.
fn fixture<T: Decide>(data: Data<T>) -> (Curve3<T>, Surface<T>, Surface<T>) {
    let k = T::from_f64;
    let frame =
        |o: Point3<T>, n: Vec3<T>| geom::Frame::new(o, n, Vec3::new(k(1.0), k(0.0), k(0.0)));
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(k(0.0), data.yp, k(0.0)),
            Vec3::new(k(0.0), k(1.0), k(0.0)),
            Vec3::new(k(1.0), k(0.0), k(0.0)),
        ),
    };
    let bore = Surface::Cylinder {
        frame: frame(
            Point3::new(data.cx, data.cy, k(0.0)),
            Vec3::new(k(0.0), k(0.0), k(1.0)),
        ),
        radius: geom::Radius::fixture(k(1.0), geom_core::Tol::witness()),
    };
    let line = Curve3::Line(geom::Line {
        origin: Point3::new(data.x0, data.y0, k(0.0)),
        dir: geom_core::UnitVec3::exact_z(),
    });
    (line, plane, bore)
}

/// A row: its name, its box, and whether every member is on both.
struct Row {
    name: &'static str,
    over: (f64, f64),
    on: bool,
}

const fn row(name: &'static str, lo: f64, hi: f64, on: bool) -> Row {
    Row {
        name,
        over: (lo, hi),
        on,
    }
}

const ROWS: [Row; 14] = [
    row("tangent", 0.2, 0.3, true),
    row("abs_less_self_positive", 0.2, 0.3, true),
    row("abs_less_self_astride", -0.3, 0.3, false),
    row("root_squared_less_self_astride", -0.3, 0.3, false),
    row("one_root_in_every_datum_astride", -0.3, 0.3, false),
    row("self_over_self_astride", -0.3, 0.3, false),
    row("abs_less_root_of_square_astride", -0.3, 0.3, true),
    row("pythagoras_astride", -0.3, 0.3, true),
    row("two_roots_squares_cancel_astride", -0.3, 0.3, false),
    row("max_less_self_astride", -0.3, 0.3, false),
    row("off_the_plane_past_the_band", 0.2, 0.3, false),
    row("off_the_bore_past_the_band", 0.2, 0.3, false),
    row("off_both_by_a_boxed_amount", 0.2, 0.3, false),
    row("off_both_by_residuals_that_cancel", 0.2, 0.3, false),
];

/// The row's data at `p`.
#[expect(
    clippy::eq_op,
    reason = "a row spells `p / p` on purpose: its form is one, its value has none at zero"
)]
fn data<T: Decide>(name: &str, p: T) -> Data<T> {
    let k = T::from_f64;
    let tangent = |y0: T, yp: T, cy: T| Data {
        x0: p,
        y0,
        yp,
        cx: p,
        cy,
    };
    match name {
        "tangent" => tangent(k(0.0), k(0.0), k(1.0)),
        "abs_less_self_positive" | "abs_less_self_astride" => tangent(p.abs() - p, k(0.0), k(1.0)),
        "root_squared_less_self_astride" => tangent(p.sqrt().powi(2) - p, k(0.0), k(1.0)),
        "one_root_in_every_datum_astride" => tangent(p.sqrt(), p.sqrt(), k(1.0) + p.sqrt()),
        "self_over_self_astride" => tangent(p / p - k(1.0), k(0.0), k(1.0)),
        "abs_less_root_of_square_astride" => tangent(p.abs() - p.powi(2).sqrt(), k(0.0), k(1.0)),
        "pythagoras_astride" => {
            let (s, c) = p.sin_cos();
            tangent(s.powi(2) + c.powi(2) - k(1.0), k(0.0), k(1.0))
        }
        // The line `√p` above the plane and `√−p` beside the bore's
        // tangent line: each residual a root, their squares `p − p`.
        "two_roots_squares_cancel_astride" => Data {
            x0: (k(0.0) - p).sqrt(),
            y0: p.sqrt(),
            yp: k(0.0),
            cx: k(0.0),
            cy: k(1.0) + p.sqrt(),
        },
        "max_less_self_astride" => tangent(p.max(k(0.0)) - p, k(0.0), k(1.0)),
        // Off a surface by `3·10⁻⁶` at every member, far less than the
        // enclosure's width: the residual's square is `9·10⁻¹²`, inside
        // the band, where the separation is not.
        "off_the_plane_past_the_band" => tangent(k(3e-6), k(0.0), k(1.0) + k(3e-6)),
        "off_the_bore_past_the_band" => tangent(k(0.0), k(0.0), k(1.0) + k(3e-6)),
        "off_both_by_a_boxed_amount" => tangent(p * k(1e-5), k(0.0), k(1.0)),
        // Off the plane by `δ − δ²/2` and inside the bore by `δ`, whose
        // implicit residual is `−δ + δ²/2`: the two residuals sum to the
        // zero form, and their squares do not.
        "off_both_by_residuals_that_cancel" => {
            let delta = p * k(1e-5);
            tangent(k(0.0), delta.powi(2) / k(2.0) - delta, k(1.0) - delta)
        }
        other => panic!("no row {other}"),
    }
}

/// Whether the member at `p` is real and on both operands within `eps`.
fn member_on(name: &str, p: f64, eps: f64) -> bool {
    let (line, plane, bore) = fixture(data::<f64>(name, p));
    [0.0, 0.3, 1.0].iter().all(|&t| {
        let at = line.eval(t);
        [&plane, &bore].iter().all(|s| {
            let r = geom_brep::implicit_residual(s, at);
            r.is_finite() && r.abs() <= eps
        })
    })
}

/// The touch's verdict over the row's box at `Sym<Interval>`: `Some` of
/// whether it decided `Zero`, `None` where the touch refused to read.
fn decided_zero(row: &Row) -> Option<bool> {
    type S = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = row.over;
    let (read, _) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let p = Sym::param_over(
            ParamSymbol::new(0xe1),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        let (line, plane, bore) = fixture(data::<S>(row.name, p));
        let lane = geom_brep::NurbsLane::<S>::certified();
        let touch = lane
            .tangent_touch(
                &line,
                (S::from_f64(0.0), S::from_f64(1.0)),
                [(&plane, true), (&bore, false)],
                band(),
            )
            .ok()?;
        let geom_brep::TouchMargin::Scalar {
            enclosure: margin, ..
        } = touch
        else {
            panic!(
                "{}: an enclosure scalar's touch is its own margin",
                row.name
            )
        };
        Some(matches!(
            geom_core::k_stats::decide_magnitude_reported(
                geom_core::test_support::StandIn::Reading,
                margin,
                band(),
            ),
            Ok((geom_core::k_stats::Magnitude::Zero, _))
        ))
    });
    read
}

#[test]
fn a_touch_identity_is_zero_only_where_every_member_is_on_both_operands() {
    let eps = band().zero();
    let mut proved = Vec::new();
    for row in &ROWS {
        // The premise: the table's `on` is what the members read.
        let (lo, hi) = row.over;
        let members: Vec<f64> = (0..=16)
            .map(|i| lo + (hi - lo) * f64::from(i) / 16.0)
            .collect();
        let on = members.iter().all(|&p| member_on(row.name, p, eps));
        assert_eq!(on, row.on, "{}: the members' reading", row.name);
        let zero = decided_zero(row);
        assert!(
            zero != Some(true) || on,
            "{}: the touch decided Zero over a box with a member off an operand or of no real \
             value",
            row.name
        );
        if zero == Some(true) {
            proved.push(row.name);
        }
    }
    // The identity is read at all: the boxed tangent line, whose
    // enclosure carries the box's width, decides Zero.
    assert!(
        proved.contains(&"tangent"),
        "the boxed tangent line decides Zero by its identity: {proved:?}"
    );
}

/// The top circle of a torus about `z`, major `major` and minor `minor`,
/// against the plane `z = minor`: the tangent seam of a plane resting on
/// a torus.
fn torus_fixture<T: Decide>(major: T, minor: T) -> (Curve3<T>, Surface<T>, Surface<T>) {
    let k = T::from_f64;
    let (z, x) = (
        Vec3::new(k(0.0), k(0.0), k(1.0)),
        Vec3::new(k(1.0), k(0.0), k(0.0)),
    );
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(k(0.0), k(0.0), minor), z, x),
    };
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), z, x),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    };
    let circle = Curve3::circle(
        Point3::new(k(0.0), k(0.0), minor),
        z,
        geom_core::Size::fixture(major),
        x,
    );
    (circle, plane, torus)
}

/// **A plane resting on a torus whose minor radius is boxed touches it
/// by identity, inside the session's budget**: the top circle's
/// residual against the torus holds `ρ = ‖w‖` and its square, and the
/// touch squares it again; the plane's height and the circle's are one
/// parameter read through two brackets, so the enclosure is as wide as
/// the box (`±0.23` here). Red where the squared identity freezes or
/// stops reducing (the touch is then undecided on its number).
#[test]
fn a_boxed_touch_against_a_torus_decides_zero_over_its_minor_radius() {
    type S = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (decided, counts) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let k = S::from_f64;
        let minor = Sym::param_over(
            ParamSymbol::new(0xe2),
            Interval::from_bounds(0.2, 0.3),
            0.2,
            0.3,
        );
        let (circle, plane, torus) = torus_fixture::<S>(k(1.0), minor);
        let lane = geom_brep::NurbsLane::<S>::certified();
        let touch = lane
            .tangent_touch(
                &circle,
                (k(0.0), k(1.0)),
                [(&plane, true), (&torus, false)],
                band(),
            )
            .unwrap_or_else(|e| panic!("the touch reads: {e:?}"));
        let geom_brep::TouchMargin::Scalar {
            enclosure: margin, ..
        } = touch
        else {
            panic!("an enclosure scalar's touch is its own margin")
        };
        geom_core::k_stats::decide_magnitude_reported(
            geom_core::test_support::StandIn::Reading,
            margin,
            band(),
        )
    });
    let (decided, margin) = decided.unwrap_or_else(|e| panic!("the touch decides: {e:?}"));
    let read = margin.diagnostic_f64_for_error_text();
    assert!(
        matches!(read, geom_core::ErrorTextReading::Enclosure { lo, hi } if hi - lo > 0.1),
        "the premise: the enclosure carries the box: {read:?}"
    );
    assert!(
        matches!(decided, geom_core::k_stats::Magnitude::Zero),
        "the touch decides Zero: {decided:?}; {counts:?}"
    );
    assert_eq!(
        (counts.symbolic, counts.frozen),
        (1, 0),
        "by its identity, unfrozen: {counts:?}"
    );
}
