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
            arc: Some(geom_brep::RunEdge::new(carrier, (iv0(t - 0.5), iv0(t)))),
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
        let (c, (t0, _)) = r.arc.as_ref().expect("an arc").parts();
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

/// A disc touching the wall at `V`: the angle it leaves the tangent plane at,
/// its radius, and how far round each of the rim's two edges runs from `V`.
#[derive(Clone, Copy, Debug)]
struct Disc {
    omega: f64,
    radius: f64,
    span: f64,
}

/// The unit disc, its rim's edges a radian long.
impl From<f64> for Disc {
    fn from(omega: f64) -> Self {
        Self {
            omega,
            radius: 1.0,
            span: 1.0,
        }
    }
}

/// The disc, its chart's origin at `V`, `u` in from the rim and `v` along it.
fn disc(
    Disc {
        omega,
        radius,
        span,
    }: Disc,
    sides: [Option<bool>; 2],
) -> (Surface<Interval>, Boundary) {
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
            Point3::origin() + (v + inward * radius),
            (-inward).cross(up),
            -inward,
        ),
        geom_core::Size::fixture(radius),
    );
    let carrier = Curve3::Circle(circle).fixture_at(geom_core::lift::Embed);
    let rim = |n: u64, (t0, t1): (f64, f64), ends: [u64; 2]| Rim {
        key: edge(n),
        arc: Some(geom_brep::RunEdge::new(carrier.clone(), (iv0(t0), iv0(t1)))),
        ends: ends.map(vertex),
        uses: vec![Use {
            plus: false,
            image: None,
            iso: None,
            curve: None,
        }],
        ..Rim::bare()
    };
    let rims = vec![rim(5, (0.0, span), [1, 15]), rim(6, (-span, 0.0), [16, 1])];
    let points = [
        (1, carrier.eval(iv0(0.0))),
        (15, carrier.eval(iv0(span))),
        (16, carrier.eval(iv0(-span))),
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
    of: Disc,
    sides: [Option<bool>; 2],
    (dw, dd): (f64, f64),
    mut ask: impl FnMut(&Piece<'_>, &Piece<'_>, &Near, (&FacePoses, &FacePoses)) -> Outcome,
) -> Outcome {
    let (sw, bw) = (wall(), wall_face());
    let (sd, bd) = disc(of, sides);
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
const WIDE: f64 = 0.75;

fn first(of: impl Into<Disc>, sides: [Option<bool>; 2], d: f64, wall_first: bool) -> Outcome {
    asked(of.into(), sides, (d, d), |x, y, near, f| {
        let (x, y, f) = if wall_first {
            (x, y, f)
        } else {
            (y, x, (f.1, f.0))
        };
        first_order(x, y, near, band(), true, f, None)
    })
}

fn read(of: impl Into<Disc>, sides: [Option<bool>; 2], d: f64, wall_first: bool) -> Outcome {
    asked(of.into(), sides, (d, d), |x, y, near, f| {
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

/// The gate's walk over the disc at `omega` and the wall, over the wall's half
/// a unit about `V` and the disc as far in as `1.2 sin ω`, short of where the
/// two meet again. `k` moves the windows about `V`, which moves the walk's
/// cuts: at 0 `V` is on them.
fn walk(omega: f64, k: f64, max_cell_pairs: usize) -> crate::clearance::BoundReport<()> {
    let (sw, bw) = (wall(), wall_face());
    let (sd, bd) = disc(omega.into(), INSIDE);
    let deep = 1.2 * omega.sin();
    let past = 2.0 * band().escalate();
    // The disc is `(1 − u)² + v² ≤ 1`; the wall's face is all but the quarter
    // short of `V`, `|v| < sin(π − u)`. A rectangle is read off its corners:
    // each region's complement here is seen from the side it lies on.
    let off = move |f: FaceKey, ((_, u1), (v0, v1)): ((f64, f64), (f64, f64))| {
        let least = if v0 <= 0.0 && v1 >= 0.0 {
            0.0
        } else {
            v0.abs().min(v1.abs())
        };
        if f == face(2) {
            (1.0 - u1).hypot(least) > 1.0 + past
        } else {
            u1 < PI && v0.abs().max(v1.abs()) + past < (PI - u1).sin()
        }
    };
    let m = [0.618_034, 0.414_214, 0.732_051, 0.236_068].map(|r: f64| ((k * r).fract()) * 0.4);
    crate::clearance::walked(
        [
            (
                face(1),
                sw,
                bw,
                (
                    (PI - 0.5 + m[0], PI + 0.5 + m[0]),
                    (-0.5 + m[1], 0.5 + m[1]),
                ),
            ),
            (
                face(2),
                sd,
                bd,
                ((-m[2].abs() * deep, deep), (-0.5 + m[3], 0.5 + m[3])),
            ),
        ],
        Box::new(off),
        crate::clearance::Budgets {
            max_cell_pairs,
            ..crate::clearance::GATE_BUDGETS
        },
        band(),
    )
}

/// **The walk parts a pair it was let split, or refuses it at once**, under
/// the gate's own budgets: from 0.5 rad down to 5° at every ε, and at ε 1e-9
/// and tighter down to 0.01 rad, `V` off the walk's cuts and on them. At 0.007
/// rad no narrow cell certifies. Red if the narrow cell is not asked.
#[test]
fn the_walk_parts_what_a_narrow_cell_let_it_split() {
    use crate::clearance::BoundVerdict;
    let fine = band().zero() < 1e-8;
    let shallow: &[f64] = if fine { &[0.02, 0.01] } else { &[] };
    for &omega in [0.5, 0.2, 5f64.to_radians()].iter().chain(shallow) {
        for k in [0.0, 1.0, 2.0] {
            let got = walk(omega, k, crate::clearance::GATE_MAX_CELL_PAIRS);
            assert!(
                matches!(got.verdict, BoundVerdict::Holds) && got.receipt.splits <= 256,
                "{omega}, windows {k}: {:?} after {} splits",
                got.verdict,
                got.receipt.splits
            );
        }
    }
    let grazing = walk(0.007, 1.0, crate::clearance::GATE_MAX_CELL_PAIRS);
    assert!(
        matches!(
            grazing.verdict,
            BoundVerdict::Refused(EngineRefusal::Uncertified { .. })
        ) && grazing.receipt.splits <= 1,
        "{:?} after {} splits",
        grazing.verdict,
        grazing.receipt.splits
    );
}

/// **A shallow opening in a wide band spends the pair budget**
/// (`work/embedgate/two-faces-opening-at-a-shallow-angle-from-a-vertex-spend-the-pair-budget-beside-it.md`):
/// at ε 1e-6 the disc 0.018 rad off the tangent plane is in the band of the
/// wall out to 0.033 from `V`, and the cells at `V` certify no farther than
/// about 0.018. The budget here is 4,096, sixteen times what any pose of the row
/// above takes. In a band a thousand times narrower the pair holds. It is the
/// limit as it stands, to be re-pinned by what parts the cells beside `V`.
#[test]
fn a_shallow_opening_in_a_wide_band_spends_the_pair_budget() {
    use crate::clearance::{BoundVerdict, CellBudget};
    let got = walk(0.018, 1.0, 4096).verdict;
    if band().zero() < 1e-8 {
        assert!(matches!(got, BoundVerdict::Holds), "{got:?}");
    } else {
        assert!(
            matches!(
                got,
                BoundVerdict::Refused(EngineRefusal::Budget {
                    stop: CellBudget::Pairs {
                        max_cell_pairs: 4096
                    },
                    ..
                })
            ),
            "{got:?}"
        );
    }
}

/// **How shallow an opening the narrow cell reads turns on how long the face's
/// next edge is, and not on the band** ([`parted_in_a_smaller`]): that edge is
/// read in [`STRIPS`] pieces of its whole span. With the rim's edges a radian
/// long the disc is split at 0.01 rad and refused at 0.007; with edges a tenth
/// as long it is split at 0.007 too. Red if the pieces are cut by the cell, or
/// by another count.
#[test]
fn how_shallow_an_opening_is_read_turns_on_the_next_edges_length() {
    let split = |omega: f64, span: f64| {
        let of = Disc {
            omega,
            radius: 1.0,
            span,
        };
        matches!(read(of, INSIDE, WIDE, true), Outcome::Split { .. })
    };
    assert!(split(0.01, 1.0), "0.01 rad, edges a radian long");
    assert!(!split(0.007, 1.0), "0.007 rad, edges a radian long");
    assert!(split(0.007, 0.1), "0.007 rad, edges a tenth as long");
}

/// **The narrow cell is as narrow as the band** ([`parted_in_a_smaller`]): a
/// disc fifty bands in radius, square to the wall. A cell twice its radius wide
/// holds more of its rim than has one sign, and certifies nothing. Red if the
/// narrow cell reaches a hundred times as far. A narrower one than the band's
/// width would read it too: the width is a choice.
#[test]
fn a_disc_fifty_bands_in_radius_is_parted_by_a_cell_a_band_wide() {
    let radius = 50.0 * band().escalate();
    let of = Disc {
        omega: FRAC_PI_2,
        radius,
        span: 1.0,
    };
    let wide = first(of, INSIDE, 2.0 * radius, true);
    assert!(!matches!(wide, Outcome::Certified { .. }), "{wide:?}");
    let mut parted = false;
    asked(of, INSIDE, (WIDE, WIDE), |x, y, near, f| {
        parted = parted_in_a_smaller(x, y, near, vertex(1), band(), f);
        Outcome::Certified { corner: false }
    });
    assert!(parted, "a cell a band wide parts it");
}

/// **A vertex a chart collapses a line to has no one place in it**
/// ([`chart_point_at`]), two edges leaving it at azimuths 0 and 2 and the cell
/// between them: a cone's apex; the same with the rulings' stored end a
/// rounding short of it, at `v = 1e-17`; and a sphere's pole, where the chart's
/// speed at the stored latitude `π/2` encloses past zero by a rounding. The far
/// end of the first edge has a place on each. Red if the first edge's end is
/// taken for the vertex, which would ask a cell at another azimuth, or if the
/// collapse is read off the chart's speed.
#[test]
fn a_collapsed_vertex_has_no_one_chart_point() {
    let frame = geom::Frame::new(
        origin(),
        Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
        Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)),
    );
    let cone = Surface::Cone {
        frame,
        half_angle: geom::HalfAngle::fixture(iv0(core::f64::consts::FRAC_PI_4)),
    };
    let sphere = Surface::Sphere {
        frame,
        radius: geom::Radius::fixture(iv0(1.0), Tol::witness()),
    };
    for (what, s, near, far) in [
        ("the apex", &cone, 0.0, 1.0),
        ("the apex, a rounding off", &cone, 1e-17, 1.0),
        ("the pole", &sphere, FRAC_PI_2, 0.5),
    ] {
        let line = |n: u64, u: f64| {
            let (p, q) = (s.point_eval(u, near), s.point_eval(u, far));
            let long = (q - p).norm();
            Rim {
                key: edge(n),
                // A chord of the meridian on the sphere: nothing here reads it
                // off its ends.
                arc: Some(geom_brep::RunEdge::new(
                    Curve3::line(p, geom_core::UnitVec3::chord(q - p).0),
                    (iv0(0.0), long),
                )),
                ends: [vertex(1), vertex(n + 10)],
                uses: vec![Use {
                    plus: true,
                    image: Some([p2((u, near)), p2((u, far))]),
                    iso: Some(Iso {
                        held: Axis::U,
                        at: iv0(u),
                        full: false,
                    }),
                    curve: None,
                }],
                ..Rim::bare()
            }
        };
        let points = [
            (1, s.point_eval(0.0, near)),
            (12, s.point_eval(0.0, far)),
            (13, s.point_eval(2.0, far)),
        ];
        let b = walled(
            vec![line(2, 0.0), line(3, 2.0)],
            &points,
            geom_brep::FaceSense::ALONG,
        )
        .with_singular(&[vertex(1)]);
        let local = at_the_corner();
        let (u, v) = ((0.9, 1.1), (near.min(far), near.max(far)));
        let piece = Piece {
            toward: None,
            face: face(1),
            surface: s,
            whole: false,
            boundary: &b,
            u,
            v,
            local: &local,
            ball: chart_ball(s, u, v),
        };
        assert_eq!(chart_point_at(&piece, vertex(1), band()), None, "{what}");
        let at = chart_point_at(&piece, vertex(12), band()).expect("a place on the chart");
        assert!(
            at[0].abs() < 1e-12 && (at[1] - far).abs() < 1e-12,
            "{what}, its far end: {at:?}"
        );
    }
}
