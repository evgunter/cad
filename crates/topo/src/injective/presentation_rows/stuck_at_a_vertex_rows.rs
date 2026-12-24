//! **Two faces stuck at the one vertex they share are asked over narrow cells
//! before they are refused** ([`parted_in_a_smaller`]).
//!
//! Every row is of the unit cylinder about `z` and a unit disc. The wall's
//! face turns 270° at the vertex `V = (1, 0, 0)`, so no cell presents it
//! there. The disc's rim touches the wall at `V` along the ruling, and the
//! disc leaves the tangent plane at a chosen angle `ω`. A point of the disc
//! `s` in from the rim's tangent stands at `s·(s − 2 sin ω)` of the wall's
//! implicit `x² + y² − 1`, so the two meet at `V` alone for `s < 2 sin ω`.

use core::f64::consts::{FRAC_PI_2, PI};

use super::*;

/// The wall's face: `V`, and an arc of an ellipse leaving it at `±135°` from
/// the way round, the face the 270° between.
fn wall_face() -> Boundary {
    let rim = |n: u64, up: f64| {
        // The section `v = up·sin(u − π)`, the chart's `V` at `u = π`.
        let carrier = ellipse(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, up),
            Vec3::new(1.0, 0.0, 0.0),
        );
        // Both leave toward lesser `u`: the first in to `V`, the second out.
        let t = -FRAC_PI_2;
        Rim {
            key: edge(n),
            arc: Some((carrier, (iv0(t - 0.5), iv0(t)))),
            ends: [vertex(n + 10), vertex(1)],
            uses: vec![Use {
                plus: up < 0.0,
                image: None,
                iso: None,
                curve: Some(ChartCurve::harmonic_for_tests(harmonic(
                    [PI - t, 0.0],
                    1.0,
                    (up, 0.0, 0.0),
                ))),
            }],
            ..Rim::bare()
        }
    };
    let rims = vec![rim(2, 1.0), rim(3, -1.0)];
    let start = |r: &Rim| {
        let (c, (t0, _)) = r.arc.as_ref().expect("an arc");
        c.eval(*t0)
    };
    let points = [
        (1, Point3::new(iv0(1.0), iv0(0.0), iv0(0.0))),
        (12, start(&rims[0])),
        (13, start(&rims[1])),
    ];
    walled(rims, &points, geom_brep::FaceSense::ALONG).with_vertex_runs(&[vertex(1)])
}

/// The ellipse about `c` with half-axes `major` and `minor`, square to one
/// another, at `c + minor` at the parameter `−π/2` and going on toward
/// `major`.
pub(super) fn ellipse(c: Vec3<f64>, major: Vec3<f64>, minor: Vec3<f64>) -> Curve3<Interval> {
    let (a, b) = (major.norm(), minor.norm());
    let u = major * (1.0 / a);
    let e = geom::Ellipse::new(
        geom::Frame::new(Point3::origin() + c, -u.cross(minor * (1.0 / b)), u),
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    );
    Curve3::Ellipse(e).fixture_at(geom_core::lift::Embed)
}

fn wall() -> Surface<Interval> {
    Surface::Cylinder {
        frame: geom::Frame::new(
            origin(),
            Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
            Vec3::new(iv0(-1.0), iv0(0.0), iv0(0.0)),
        ),
        radius: geom::Radius::fixture(iv0(1.0), Tol::witness()),
    }
}

/// The disc leaving the wall's tangent plane at `omega`, its chart's origin at
/// `V`, `u` in from the rim and `v` along it.
fn disc(omega: f64, sides: [Option<bool>; 2]) -> (Surface<Interval>, Boundary) {
    let inward = Vec3::new(-omega.sin(), omega.cos(), 0.0);
    let up = Vec3::new(0.0, 0.0, 1.0);
    let v = Vec3::new(1.0, 0.0, 0.0);
    let frame = geom::Frame::new(
        Point3::origin() + v.map(at),
        inward.cross(up).map(at),
        inward.map(at),
    );
    let circle = geom::Circle::new(
        geom::Frame::new(
            Point3::origin() + (v + inward),
            (-inward).cross(up),
            -inward,
        ),
        geom_core::Size::fixture(1.0),
    );
    let carrier = Curve3::Circle(circle).fixture_at(geom_core::lift::Embed);
    let rim = |n: u64, (t0, t1): (f64, f64), ends: [u64; 2]| Rim {
        key: edge(n),
        arc: Some((carrier.clone(), (iv0(t0), iv0(t1)))),
        ends: ends.map(vertex),
        uses: vec![Use {
            plus: false,
            image: None,
            iso: None,
            curve: None,
        }],
        ..Rim::bare()
    };
    let rims = vec![rim(5, (0.0, 1.0), [1, 15]), rim(6, (-1.0, 0.0), [16, 1])];
    let points = [
        (1, carrier.eval(iv0(0.0))),
        (15, carrier.eval(iv0(1.0))),
        (16, carrier.eval(iv0(-1.0))),
    ];
    let mut b = walled(rims, &points, geom_brep::FaceSense::ALONG).with_vertex_runs(&[vertex(1)]);
    let along = [(5, End::Start), (6, End::Finish)]
        .into_iter()
        .zip(sides)
        .filter_map(|((n, end), outward)| {
            Some(KeptAlong {
                edge: edge(n),
                end,
                face: face(1),
                outward: outward?,
            })
        })
        .collect();
    b.facts.as_mut().expect("facts").along = BTreeMap::from([(vertex(1), along)]);
    (Surface::Plane { frame }, b)
}

/// What `ask` answers of the pair, over cells reaching `d` about `V`.
fn asked(
    omega: f64,
    sides: [Option<bool>; 2],
    (dw, dd): (f64, f64),
    ask: impl Fn(&Piece<'_>, &Piece<'_>, &Near, (&FacePoses, &FacePoses)) -> Outcome,
) -> Outcome {
    let (sw, bw) = (wall(), wall_face());
    let (sd, bd) = disc(omega, sides);
    let local = at_the_corner();
    let piece = |n, surface, boundary, (u, v): (f64, f64), d: f64| {
        let (u, v) = ((u - d, u + d), (v - d, v + d));
        Piece {
            toward: None,
            face: face(n),
            surface,
            whole: false,
            boundary,
            u,
            v,
            local: &local,
            ball: chart_ball(surface, u, v),
        }
    };
    let none = FacePoses::default();
    ask(
        &piece(1, &sw, &bw, (PI, 0.0), dw),
        &piece(2, &sd, &bd, (0.0, 0.0), dd),
        &vertex_1_alone(),
        (&none, &none),
    )
}

/// Both the rim's edges inside the cylinder, as tier 3 keeps them.
const INSIDE: [Option<bool>; 2] = [Some(false); 2];

/// A width of cell at which the rim turns too far for its bend to have a sign.
const WIDE: f64 = 0.6;

fn first(omega: f64, sides: [Option<bool>; 2], d: f64, wall_first: bool) -> Outcome {
    asked(omega, sides, (d, d), |x, y, near, f| {
        let (x, y, f) = if wall_first {
            (x, y, f)
        } else {
            (y, x, (f.1, f.0))
        };
        first_order(x, y, near, band(), true, f, None)
    })
}

fn read(omega: f64, sides: [Option<bool>; 2], d: f64, wall_first: bool) -> Outcome {
    asked(omega, sides, (d, d), |x, y, near, f| {
        let (x, y, f) = if wall_first {
            (x, y, f)
        } else {
            (y, x, (f.1, f.0))
        };
        departure(x, y, near, band(), true, f)
    })
}

/// **A pair a narrow cell parts is split, and not refused as stuck
/// together** ([`parted_in_a_smaller`]): the disc square to the wall and 5°
/// off its tangent plane, the two faces in either order. Over a wide cell the
/// first-order separators refuse it at once, since the rim's bend off the
/// wall has no one sign there; the pair splits, and a cell of a hundredth
/// certifies it. Red if the narrow cell is not asked.
#[test]
fn a_pair_a_narrow_cell_parts_is_split_and_not_refused() {
    for (degrees, wall_first) in [(90.0_f64, true), (5.0, false)] {
        let omega = degrees.to_radians();
        let got = first(omega, INSIDE, WIDE, wall_first);
        assert!(matches!(got, Outcome::Refuse(_)), "{degrees}: {got:?}");
        let got = read(omega, INSIDE, WIDE, wall_first);
        assert!(
            matches!(got, Outcome::Split { shared: SharedCell::Vertex(v), .. } if v == vertex(1)),
            "{degrees}: {got:?}"
        );
        let got = read(omega, INSIDE, 0.01, wall_first);
        assert!(
            matches!(got, Outcome::Certified { .. }),
            "{degrees}: {got:?}"
        );
    }
}

/// The pair refused at once at `V`, over a narrow cell and a wide one.
fn refused_at_once(what: &str, omega: f64, sides: [Option<bool>; 2]) {
    for (d, wall_first) in [(0.1, true), (WIDE, false)] {
        let got = read(omega, sides, d, wall_first);
        assert!(
            matches!(
                got,
                Outcome::Refuse(EngineRefusal::Uncertified {
                    shared: SharedCell::Vertex(v),
                    ..
                }) if v == vertex(1)
            ),
            "{what}, {d}: {got:?}"
        );
    }
}

/// **A pair whose sine reads zero is refused at once, as before**
/// ([`parted_in_a_smaller`]): the disc in the wall's tangent plane, or off it
/// by a tenth of the band. The sine is levered at the pair's own extent, so
/// the narrow cell reads the same zero. Red if a pair stuck together is split
/// without being asked.
#[test]
fn a_pair_whose_sine_reads_zero_is_refused_at_once() {
    refused_at_once("in the tangent plane", 0.0, INSIDE);
    let grazing = 0.1 * band().escalate();
    refused_at_once("a tenth of the band off it", grazing, INSIDE);
}

/// **A pair tier 3 keeps no side for, or the other side, is refused at once,
/// as before** ([`parted_in_a_smaller`]): the disc square to the wall, no side
/// kept of its rim, or the rim kept outside the cylinder, along both its edges
/// or one. The narrow cell is held to the same facts. Red if a pair stuck
/// together is split without being asked.
#[test]
fn a_pair_tier_3_does_not_side_with_is_refused_at_once() {
    for (what, sides) in [
        ("no side kept", [None; 2]),
        ("the other side", [Some(true); 2]),
        ("the other side along one edge", [Some(false), Some(true)]),
    ] {
        refused_at_once(what, FRAC_PI_2, sides);
    }
}
