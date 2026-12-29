//! **A torus cut in two by a plane unites again**, in both operand orders. The
//! two parts' walls are faces of the torus's one record that meet along the
//! section, and the union describes that edge between them (`topo`'s
//! `describe_edges`). The section is a fitted spline outside the hole, and
//! through the hole a pair of ovals, each an exact spiric.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom_core::{Band, Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{arc_polygon, brick, revolved_about_y};
use topo::test_support::{finished, volume_at};
use topo::{AtRestBody, BooleanError, BooleanResult, EdgeCarrierSite};

/// The width a volume is asked at, in metres of mean displacement of its
/// boundary.
const WIDTH: f64 = 1e-4;

/// The whole torus's volume, of radii 2 and 1.
const WHOLE: f64 = 4.0 * PI * PI;

fn built(what: &str, got: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match got {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    }
}

/// The torus of radii 2 and 1 about `y`.
fn torus(tol: Tol) -> AtRestBody<f64> {
    let ring = arc_polygon(2, 1.0, Point2::new(2.0, 0.0));
    let body = revolved_about_y(ring, Revolution::Full, tol);
    finished("the torus", body, tol)
}

/// The brick that holds all of the torus from `x = from` to `to`.
fn between(from: f64, to: f64, tol: Tol) -> AtRestBody<f64> {
    let brick = brick::<f64>((from, to), (-3.0, 3.0), (-5.0, 5.0), tol);
    finished("the block", brick, tol)
}

/// The torus's part at `x < c`, and its part past it.
fn cut_at(c: f64, torus: &AtRestBody<f64>, tol: Tol) -> [AtRestBody<f64>; 2] {
    let block = between(c, 5.0, tol);
    [
        built("torus less block", topo::subtract(torus, &block, tol)),
        built("torus in block", topo::intersect(torus, &block, tol)),
    ]
}

/// **The torus's volume at `x < c`, `|c| < 1`**: over the tube's disc the
/// circle of radius `ρ` holds `2π − 2·acos(c/ρ)` of its turn there. With the
/// disc's coordinate a sine, the integrand is smooth and periodic, so the equal
/// steps' sum is exact to rounding.
fn volume_below(c: f64) -> f64 {
    let n = 400;
    let step = 2.0 * PI / f64::from(n);
    let sum: f64 = (0..n)
        .map(|i| {
            let (s, cos) = (step * f64::from(i)).sin_cos();
            let rho = 2.0 + s;
            cos * cos * rho * (2.0 * PI - 2.0 * (c / rho).acos())
        })
        .sum();
    sum * step
}

/// `got` holds `volume`, in `cells` vertices, edges and faces.
fn holds(what: &str, got: &AtRestBody<f64>, volume: f64, cells: [usize; 3], tol: Tol) {
    let read = volume_at(what, got, tol, WIDTH);
    let off = (read.volume - volume).abs();
    // A closed form's pad is zero, and the sum rounds.
    assert!(
        off <= read.volume_pad.max(1e-12),
        "{what}: {off:e} off, pad {:e}",
        read.volume_pad
    );
    let held = [
        got.vertices().count(),
        got.edges().count(),
        got.faces().count(),
    ];
    assert_eq!(held, cells, "{what}: vertices, edges, faces");
}

/// The torus of radii 2 and 1 about `y`, cut by the plane `x = c`: outside its
/// hole, on its spine and between. Each of its two walls is cut in three, with
/// one closed handle.
#[test]
fn a_torus_cut_in_two_unites_again() {
    let tol = Tol::witness();
    let torus = torus(tol);
    for x in [1.2, 1.5, 1.7, 2.0, 2.6] {
        let [low, high] = cut_at(x, &torus, tol);
        for (order, a, b) in [("low first", &low, &high), ("high first", &high, &low)] {
            let what = format!("cut at {x}, {order}");
            let got = built(&what, topo::union(a, b, tol));
            holds(&what, &got, WHOLE, [6, 12, 6], tol);
        }
    }
}

/// **A torus cut through its hole unites again**: on either side of its axis,
/// through it, a little off it, and near the hole's rim. The uncut torus's two
/// walls are each cut in two, along both ovals. Red where the walk does not
/// read two arcs of one oval, and where one torus on both sides of an oval is
/// given no contact.
#[test]
fn a_torus_cut_through_its_hole_unites_again() {
    let tol = Tol::witness();
    let torus = torus(tol);
    holds("uncut", &torus, WHOLE, [2, 4, 2], tol);
    for x in [-0.5, 0.0, 0.01, 0.2, 0.5, 0.9, 0.99] {
        let [low, high] = cut_at(x, &torus, tol);
        let below = volume_below(x);
        holds(&format!("below {x}"), &low, below, [4, 6, 4], tol);
        holds(&format!("past {x}"), &high, WHOLE - below, [4, 6, 4], tol);
        for (order, a, b) in [("low first", &low, &high), ("high first", &high, &low)] {
            let what = format!("cut at {x}, {order}");
            let got = built(&what, topo::union(a, b, tol));
            holds(&what, &got, WHOLE, [4, 8, 4], tol);
        }
    }
}

/// **The two halves share no solid**: each less the other is itself, and the
/// two meet in nothing.
#[test]
fn a_torus_halved_through_its_hole_has_halves_that_share_nothing() {
    let tol = Tol::witness();
    let c = 0.5;
    let [low, high] = cut_at(c, &torus(tol), tol);
    let below = volume_below(c);
    for (what, a, b, volume) in [
        ("low, high", &low, &high, below),
        ("high, low", &high, &low, WHOLE - below),
    ] {
        let less = built(what, topo::subtract(a, b, tol));
        holds(what, &less, volume, [4, 6, 4], tol);
        let both = topo::intersect(a, b, tol);
        assert!(matches!(both, Ok(BooleanResult::Empty)), "{what}: {both:?}");
    }
}

/// **A torus cut in three through its hole unites again**, whichever two come
/// first: its outer parts, which do not touch, or the middle with one.
#[test]
fn a_torus_cut_in_three_through_its_hole_unites_again() {
    let tol = Tol::witness();
    let torus = torus(tol);
    let part = |what: &str, from: f64, to: f64| {
        built(what, topo::intersect(&torus, &between(from, to, tol), tol))
    };
    let c = 0.5;
    let left = part("left", -5.0, -c);
    let mid = part("middle", -c, c);
    let right = part("right", c, 5.0);
    let (outer, inner) = (volume_below(-c), volume_below(c) - volume_below(-c));
    holds("middle", &mid, inner, [8, 12, 8], tol);
    for (what, a, b, last, volume, cells) in [
        (
            "left, middle",
            &left,
            &mid,
            &right,
            outer + inner,
            [8, 14, 8],
        ),
        ("left, right", &left, &right, &mid, 2.0 * outer, [8, 12, 8]),
    ] {
        let two = built(what, topo::union(a, b, tol));
        holds(what, &two, volume, cells, tol);
        for (order, a, b) in [("first", &two, last), ("last", last, &two)] {
            let what = format!("{what} {order}");
            let got = built(&what, topo::union(a, b, tol));
            holds(&what, &got, WHOLE, [8, 16, 8], tol);
        }
    }
}

/// **The united torus is cut again** where the plane is clear of the ovals the
/// first cut left on it, and is itself in the uncut one. A plane that lies on
/// or crosses such an oval is refused by name: no reading of a spiric against a
/// plane is wired there
/// (`work/reachhold/spiric-operand-edges-reopen-with-their-first-producer.md`).
#[test]
fn a_torus_united_from_two_is_cut_again() {
    let tol = Tol::witness();
    let torus = torus(tol);
    let [low, high] = cut_at(0.5, &torus, tol);
    let one = built("united", topo::union(&low, &high, tol));
    let again = -0.3;
    let below = volume_below(again);
    let block = between(again, 5.0, tol);
    let less = built("less", topo::subtract(&one, &block, tol));
    holds("less", &less, below, [4, 6, 4], tol);
    let within = built("in", topo::intersect(&one, &block, tol));
    holds("in", &within, WHOLE - below, [8, 14, 8], tol);
    let same = built("in the uncut", topo::intersect(&one, &torus, tol));
    holds("in the uncut", &same, WHOLE, [4, 8, 4], tol);

    let corner = brick::<f64>((0.2, 5.0), (0.3, 3.0), (-5.0, 5.0), tol);
    for (what, tool) in [
        ("on the oval", between(0.5, 5.0, tol)),
        ("across the oval", finished("the corner", corner, tol)),
    ] {
        let got = topo::subtract(&one, &tool, tol);
        assert!(
            matches!(
                got,
                Err(BooleanError::EdgeCarrierUnsupported {
                    site: EdgeCarrierSite::PlanarCrossing,
                    ..
                })
            ),
            "{what}: {got:?}"
        );
    }
}

/// **Beside the hole's rim, where the two ovals run together, a cut and its
/// union are the torus or a refusal**, 1, 10 and 1000 zeros to either side. A
/// cut 1000 zeros off builds at `1e-6`, and at a finer ε refuses
/// (`work/sectarms/a-torus-cut-beside-its-holes-rim-refuses-the-cut-or-the-union.md`).
#[test]
fn a_torus_cut_beside_its_holes_rim_is_never_a_wrong_body() {
    let tol = Tol::witness();
    let torus = torus(tol);
    let zero = Band::linear(tol).unwrap().zero();
    let volume = |what: &str, got: Result<BooleanResult<f64>, BooleanError>| match got {
        Ok(BooleanResult::Body(b)) => Some((volume_at(what, &b.body, tol, WIDTH), b.body)),
        Ok(other) => panic!("{what}: {other:?}"),
        Err(_) => None,
    };
    let mut parts = 0;
    for n in [-1000.0, -10.0, -1.0, 0.0, 1.0, 10.0, 1000.0] {
        let block = between(1.0 + n * zero, 5.0, tol);
        let low = volume("less", topo::subtract(&torus, &block, tol));
        let high = volume("in", topo::intersect(&torus, &block, tol));
        let (Some((below, low)), Some((past, high))) = (low, high) else {
            continue;
        };
        parts += 1;
        let off = (below.volume + past.volume - WHOLE).abs();
        assert!(
            off <= below.volume_pad + past.volume_pad,
            "{n} zeros: the parts are {off:e} off"
        );
        for (a, b) in [(&low, &high), (&high, &low)] {
            if let Some((read, _)) = volume("united", topo::union(a, b, tol)) {
                let off = (read.volume - WHOLE).abs();
                assert!(off <= read.volume_pad, "{n} zeros: {off:e} off");
            }
        }
    }
    if zero >= 1e-6 {
        assert_eq!(parts, 2, "the cuts 1000 zeros off build");
    }
}
