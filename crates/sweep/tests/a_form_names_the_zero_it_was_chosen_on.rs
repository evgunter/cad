//! **A form chosen on a Zero names it, whichever door chose it.** A run
//! of segments swept into one wall, a torus closed to its horn, a half
//! turn's two caps kept as one plane, two turns continued about one axis,
//! a blend's round end and an offset's corner are each that form only
//! while a margin is zero, and the form states nothing of it. So its
//! numbers carry the Zero (`geom_core::sym::resting`): a proof that reads
//! them answers for it (`docs/DESIGN.md` `[coincidence.structural]`).
//!
//! Each row builds one body twice: with the numbers that meet written as
//! two variables, where the form rests on something open, and as one,
//! where it does not. Each is red where its door mints the form without
//! the Zero, or where an identity stops discharging.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::sym::deferred::{rests_or_why, with_deferred_session};
use geom_core::sym::resting::Rests;
use geom_core::{ParamSymbol, Point2, Real, Sym, SymBudget, SymRetry, SymRules, Tol, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{extruded, revolved_about_y_at};
use sweep::{PathLeg, Revolution, RevolveAxis, path_sweep};
use topo::Body;

type S = Sym<f64>;
/// A closed outline: each vertex with the bulge of the segment it starts.
type Meridian = Vec<(Point2<S>, S)>;

fn p(name: &str, v: f64) -> S {
    Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), v)
}

fn lit(v: f64) -> S {
    S::from_f64(v)
}

fn at(x: S, y: S) -> Point2<S> {
    Point2::new(x, y)
}

fn in_session<R>(f: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 128,
    };
    with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), f).0
}

fn stands<X: geom_core::scalar_map::MapScalar<S>>(x: &X) -> bool {
    rests_or_why(Rests::of_all(x)).is_ok()
}

/// Whether each surface of `body` that is `kind` rests on nothing open,
/// the open ones first.
fn stands_of(body: &Body<S>, kind: fn(&Surface<S>) -> bool) -> Vec<bool> {
    let mut got: Vec<bool> = body
        .described_surfaces()
        .filter(|(_, s)| kind(s))
        .map(|(_, s)| stands(s))
        .collect();
    got.sort_unstable();
    got
}

fn is_plane(s: &Surface<S>) -> bool {
    matches!(s, Surface::Plane { .. })
}

fn revolved(meridian: Meridian) -> Body<S> {
    revolved_about_y_at::<S>(meridian, Revolution::Full, Tol::witness())
}

/// `tan(θ/4)`, the bulge of an arc of `turn` quarters.
fn bulge(quarters: f64) -> f64 {
    (quarters * std::f64::consts::FRAC_PI_8).tan()
}

/// A block whose side is drawn as two lines meeting at `mid`. The side is
/// one plane only while the three points are on one line; `x = 1` alone
/// is that line where all three read it.
#[test]
fn a_wall_swept_by_two_lines_rests_on_their_being_one_line() {
    for (mid, open) in [("m", 1), ("x", 0)] {
        let got = in_session(|| {
            let corners = [
                at(lit(0.0), lit(0.0)),
                at(p("x", 1.0), lit(0.0)),
                at(p(mid, 1.0), p("h", 0.5)),
                at(p("x", 1.0), lit(1.0)),
                at(lit(0.0), lit(1.0)),
            ];
            let outline = bulge_loop(corners.map(|c| (c, lit(0.0))).to_vec());
            let body = extruded(SketchPlane::xy(), vec![outline], lit(1.0), Tol::witness());
            stands_of(&body, is_plane)
        });
        assert_eq!(got.len(), 6, "{mid}: one side, not two");
        assert_eq!(got.iter().filter(|s| !**s).count(), open, "{mid}");
    }
}

/// **A loft's wall is a plane only while its sections make it one.** A
/// square lofted up to the same square through `n` sections, but for one
/// corner of the last, `y` along one of its sides and off the other: where
/// that is a variable, the wall it leaves is a plane at this value alone, and
/// rests on it. As the number 0 every wall is a plane at every value of the
/// rest.
#[test]
fn a_lofts_flat_wall_rests_on_its_sections_making_it_one() {
    for (y, open) in [(p as fn(&str, f64) -> S, 1), (|_, v| lit(v), 0)] {
        for (sections, degree) in [(2, 1), (3, 2)] {
            let got = in_session(|| {
                let square = |y: S| {
                    vec![ProfileLoop::polygon([
                        at(lit(0.0), y),
                        at(p("w", 1.0), lit(0.0)),
                        at(p("w", 1.0), p("d", 1.0)),
                        at(lit(0.0), p("d", 1.0)),
                    ])]
                };
                let mut stack = vec![square(lit(0.0)); sections - 1];
                stack.push(square(y("y", 0.0)));
                let places: Vec<SketchPlane<S>> = (0..sections)
                    .map(|k| {
                        SketchPlane::xy_at(geom_core::Point3::new(
                            lit(0.0),
                            lit(0.0),
                            S::from_f64(k as f64),
                        ))
                    })
                    .collect();
                let lofted = sweep::test_support::loft_body_construction::<S>(
                    &stack,
                    &places,
                    &sweep::LoftMatch::InOrder,
                    degree,
                    Tol::witness(),
                )
                .unwrap();
                stands_of(&lofted.body, is_plane)
            });
            assert_eq!(got.len(), 6, "{sections} sections: every wall a plane");
            let resting = got.iter().filter(|s| !**s).count();
            assert_eq!(resting, open, "{sections} sections: {got:?}");
        }
    }
}

/// The meridian of a wall of each kind of revolution, drawn as two
/// segments that meet at a point, or turn by a bulge, `off` from the one
/// line or circle they are pieces of. The wall is read on the second
/// piece, whose own Zeros hold but on the cone, which reads none: what
/// is open is the joint.
fn split_walls(off: S) -> [(&'static str, Meridian); 6] {
    let straight = |x: f64, y: f64| (at(lit(x), lit(y)), lit(0.0));
    let shifted = |x: f64, y: f64| (at(lit(x) + off, lit(y)), lit(0.0));
    let raised = |x: f64, y: f64| (at(lit(x), lit(y) + off), lit(0.0));
    let (foot, top, bore) = (straight(1.5, 0.0), straight(0.5, 2.0), straight(0.5, 0.0));
    // A quarter circle's bulge, `√2 − 1`, as the number it is.
    let quarter = lit(2.0).sqrt() - lit(1.0);
    let arc = |x: f64, y: f64, bulge| (at(lit(x), lit(y)), bulge);
    // A half circle about `(x, 0)` of radius `½`, as two quarters.
    let half = |x: f64| [arc(x, -0.5, quarter + off), arc(x + 0.5, 0.0, quarter)];
    let [low, mid] = half(0.0);
    let [spindle_low, spindle_mid] = half(0.25);
    [
        (
            "cylinder",
            vec![
                bore,
                shifted(1.5, 0.0),
                straight(1.5, 1.0),
                straight(1.5, 2.0),
                top,
            ],
        ),
        (
            "cone",
            vec![bore, foot, shifted(1.25, 1.0), straight(1.0, 2.0), top],
        ),
        (
            "plane",
            vec![
                raised(0.5, 0.0),
                straight(1.0, 0.0),
                foot,
                straight(1.5, 2.0),
                top,
            ],
        ),
        ("sphere", vec![low, mid, straight(0.0, 0.5)]),
        (
            "spindle",
            vec![
                straight(0.0, -0.5),
                spindle_low,
                spindle_mid,
                straight(0.25, 0.5),
                straight(0.0, 0.5),
            ],
        ),
        ("torus", {
            let half = |y: f64, bulge| arc(2.0, y, bulge);
            vec![half(-0.5, lit(1.0)), half(0.5, lit(1.0) + off)]
        }),
    ]
}

/// A wall of revolution drawn as two segments is one surface only while
/// the two are pieces of one line or circle.
#[test]
fn a_wall_of_revolution_swept_by_two_segments_rests_on_their_being_one() {
    for (off, holds) in [(p as fn(&str, f64) -> S, false), (|_, v| lit(v), true)] {
        let kinds = in_session(|| {
            split_walls(off("off", 0.0)).map(|(kind, meridian)| {
                let body = revolved(meridian);
                let open = body
                    .described_surfaces()
                    .filter(|(_, s)| !stands(*s))
                    .count();
                (kind, body.described_surfaces().count(), open)
            })
        });
        for (kind, walls, open) in kinds {
            let want = match (kind, holds) {
                (_, true) => 0,
                // Its one wall is its whole boundary.
                _ => 1,
            };
            assert_eq!(open, want, "{kind}, of {walls}");
        }
    }
}

/// An arc that leaves the axis tangent to it sweeps a horn torus, whose
/// major radius is written as its minor one only while its circle just
/// reaches the axis.
#[test]
fn a_horns_major_radius_rests_on_its_circle_reaching_the_axis() {
    let got = in_session(|| {
        let straight = || lit(0.0);
        let body = revolved(vec![
            (at(lit(0.0), lit(0.0)), p("b", bulge(1.0))),
            (at(p("r", 0.5), p("d", -0.5)), straight()),
            (at(p("r", 0.5), lit(1.0)), straight()),
            (at(lit(0.0), lit(1.0)), straight()),
        ]);
        stands_of(&body, |s| {
            matches!(s, Surface::Torus { .. } | Surface::Spindle { .. })
        })
    });
    assert_eq!(got, [false]);
}

/// A drum quarter whose section touches the axis, revolved a half turn,
/// keeps one plane across the axis. That plane is one only where the
/// angle is the half turn.
#[test]
fn a_half_turns_kept_plane_rests_on_its_angle() {
    for (angle, planes) in [
        (p as fn(&str, f64) -> S, [false, true, true]),
        (|_, _| S::pi(), [true; 3]),
    ] {
        let got = in_session(|| {
            let straight = || lit(0.0);
            let body = revolved_about_y_at::<S>(
                vec![
                    (at(lit(0.0), p("e", 0.0)), straight()),
                    (at(p("c", 1.0), p("e", 0.0)), straight()),
                    (at(p("c", 1.0), p("g", 2.0)), straight()),
                    (at(lit(0.0), p("g", 2.0)), straight()),
                ],
                Revolution::Partial(angle("t", std::f64::consts::PI)),
                Tol::witness(),
            );
            stands_of(&body, is_plane)
        });
        assert_eq!(got, planes);
    }
}

/// A square swept along two turns whose axes agree is one turn about the
/// first's: its walls are read about that axis only while the second is
/// the same line.
#[test]
fn a_continued_turns_walls_rest_on_the_two_axes_being_one() {
    for (second, holds) in [("d", false), ("c", true)] {
        let got = in_session(|| {
            let corner = |x, y| at(lit(x), lit(y));
            let square = ProfileLoop::polygon([
                corner(1.0, -0.5),
                corner(2.0, -0.5),
                corner(2.0, 0.5),
                corner(1.0, 0.5),
            ]);
            let section = Profile::new(SketchPlane::xy(), vec![square])
                .validate(Tol::witness())
                .unwrap();
            let turn = |name| PathLeg::Turn {
                axis: RevolveAxis {
                    origin: at(p(name, 0.0), lit(0.0)),
                    dir: Vec2::new(lit(0.0), lit(1.0)),
                },
                angle: lit(-0.5),
            };
            let swept = path_sweep(&section, &[turn("c"), turn(second)], Tol::witness()).unwrap();
            stands_of(&swept.body, |s| matches!(s, Surface::Cylinder { .. }))
        });
        assert_eq!(got, [holds; 2], "{second}");
    }
}

/// A block's top edge filleted, one side of the block drawn between two
/// heights: the band ends on that side in a circle only while the side is
/// square to the edge.
#[test]
fn a_fillets_round_end_rests_on_its_cap_being_square() {
    for (other, open) in [("f", 1), ("e", 0)] {
        let got = in_session(|| {
            let corners = [
                at(lit(0.0), p("e", 0.0)),
                at(lit(1.0), p(other, 0.0)),
                at(lit(1.0), lit(1.0)),
                at(lit(0.0), lit(1.0)),
            ];
            let outline = bulge_loop(corners.map(|c| (c, lit(0.0))).to_vec());
            let block = extruded(SketchPlane::xy(), vec![outline], lit(1.0), Tol::witness());
            let on_edge = |e: &topo::Edge| {
                [e.he_plus, e.he_minus].iter().all(|&he| {
                    let q = block.half_edge_start_point(he).unwrap();
                    q.x.value().abs() < 1e-9 && (q.z.value() - 1.0).abs() < 1e-9
                })
            };
            let edge = block.edges().find(|(_, e)| on_edge(e)).unwrap().0;
            let source = sweep::test_support::at_rest(&block, Tol::witness());
            let out = sweep::blend::build::fillet_edges(&source, &[edge], lit(0.2), Tol::witness())
                .unwrap();
            let body: &Body<S> = &out.body;
            let mut round: Vec<bool> = body
                .edges()
                .map(|(k, _)| body.stored_curve(k).unwrap().carrier())
                .filter(|c| matches!(c, Curve3::Circle(_)))
                .map(stands)
                .collect();
            round.sort_unstable();
            round
        });
        assert_eq!(got.len(), 2, "{other}: a round end at either cap");
        assert_eq!(got.iter().filter(|s| !**s).count(), open, "{other}");
    }
}

/// The corners of `meridian`'s body once each face has moved inward by
/// its own `inward`, those that rest on something open.
fn moved_corners(meridian: Meridian, inward: impl Fn(&Surface<S>) -> S) -> Vec<[f64; 3]> {
    let mut body = revolved(meridian);
    let moves: Vec<topo::ChartMove<S>> = body
        .faces()
        .map(|(face, f)| {
            let along = if f.sense.same_sense() { 1.0 } else { -1.0 };
            topo::ChartMove {
                faces: vec![face],
                distance: -inward(body.face_surface(face).unwrap()) * lit(along),
            }
        })
        .collect();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    topo::offset_charts_together(&mut body, &moves, band, Tol::witness()).unwrap();
    body.vertex_points()
        .filter(|(_, q)| !stands(q))
        .map(|(_, q)| [q.x.value(), q.y.value(), q.z.value()])
        .collect()
}

/// A cone's apex moves along the axis only while it is on it.
#[test]
fn an_offset_apex_rests_on_its_being_on_the_axis() {
    for (tip, open) in [(p as fn(&str, f64) -> S, 1), (|_, v| lit(v), 0)] {
        let got = in_session(|| {
            let straight = || lit(0.0);
            let meridian = vec![
                (at(lit(0.0), lit(0.0)), straight()),
                (at(lit(1.0), lit(0.0)), straight()),
                (at(tip("tip", 0.0), lit(1.0)), straight()),
            ];
            moved_corners(meridian, |_| lit(0.1))
        });
        assert_eq!(got.len(), open, "{got:?}");
    }
}

/// A capsule's wall runs tangent into its dome, and still does once both
/// have moved, only while the two move alike: the corner between them is
/// the foot of the dome's centre on the wall.
#[test]
fn an_offset_corner_at_a_tangency_rests_on_it() {
    for (by, open) in [(p as fn(&str, f64) -> S, 1), (|_, v| lit(v), 0)] {
        let got = in_session(|| {
            let straight = || lit(0.0);
            let meridian = vec![
                (at(lit(0.0), lit(0.0)), straight()),
                (at(lit(0.5), lit(0.0)), straight()),
                (at(lit(0.5), lit(1.0)), lit(2.0).sqrt() - lit(1.0)),
                (at(lit(0.0), lit(1.5)), straight()),
            ];
            moved_corners(meridian, |s| match s {
                Surface::Sphere { .. } => by("dome", 0.1),
                _ => by("wall", 0.1),
            })
        });
        assert_eq!(got.len(), open, "{got:?}");
    }
}

/// A block whose top moves along its normal keeps the edge and the
/// corners it has on a side wall only while the wall stands square to
/// it. The wall's other end is `b` across from the wall's foot.
#[test]
fn an_offsets_held_edge_and_corners_rest_on_their_wall_being_square() {
    for (b, edges, corners) in [(p as fn(&str, f64) -> S, 1, 2), (|_, v| lit(v), 0, 0)] {
        let got = in_session(|| {
            let quad = ProfileLoop::polygon([
                at(lit(0.0), lit(0.0)),
                at(lit(1.0), lit(0.0)),
                at(b("b", 1.0), lit(1.0)),
                at(lit(0.0), lit(1.0)),
            ]);
            let mut body = extruded(SketchPlane::xy(), vec![quad], lit(1.0), Tol::witness());
            let (top, _) = body
                .faces()
                .find(|&(face, _)| match body.face_surface(face).unwrap() {
                    Surface::Plane { frame, .. } => {
                        frame.axis().y.value().abs() > 0.5 && frame.origin().y.value() > 0.5
                    }
                    _ => false,
                })
                .unwrap();
            topo::replace_face_offset(
                &mut body,
                top,
                lit(0.1),
                Tol::witness(),
                geom_core::WorkAllowance::ONE,
            )
            .unwrap();
            let edges = body
                .edges()
                .filter(|&(k, _)| !stands(body.stored_curve(k).unwrap().carrier()))
                .count();
            let corners = body.vertex_points().filter(|(_, q)| !stands(q)).count();
            (edges, corners)
        });
        assert_eq!(got, (edges, corners));
    }
}
