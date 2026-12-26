//! **Predicate 2's reach, beside a circular band and across scalars.**
//!
//! A drum's convex top rim against a box void and a ball void; a boss's
//! concave foot against a wall hovering over the plate; a ledge whose
//! convex and concave edges are requested together. Each refusal stands
//! beside a control that builds. The interval rows read faces that are
//! not coaxial with the band — planes parallel to its axis, a sphere off
//! it — and must give f64's verdict. The rest read an open link's
//! window: a spine with a tangent end face (a typed run-out, not an
//! unbounded window), and an open arc, metered over its own arc alone.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Interval, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::blend::{BlendError, BlendRequest, fillet_edges};
use sweep::test_support::{RealizedBody, RevolvedBody, band_reach, corners, finished, keyed};
use topo::{AtRestBody, Body, EdgeKey, EntityId, validate_geometric};

use crate::common::beside::{Said, said};
use crate::common::cavity::{brick, cut, edges_with_corners, rod};
use crate::common::interval::iv;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).expect("the witness band")
}

/// The union of a finished `a` and the fixture `b`, finished.
fn fuse(a: &AtRestBody<f64>, b: &Body<f64>) -> AtRestBody<f64> {
    let t = tol();
    let b = sweep::test_support::finished("b", b.clone(), t);
    topo::union(a, &b, t)
        .expect("the union succeeds")
        .body()
        .expect("the union leaves material")
        .body
        .clone()
}

/// The fillet's body, tier-3 valid, with its volume; or its refusal.
fn built(
    what: &str,
    body: &AtRestBody<f64>,
    edges: &[topo::EdgeKey],
    r: f64,
) -> Result<f64, BlendError> {
    let f = fillet_edges(body, edges, r, tol()).map_err(|e| e.error)?;
    assert_eq!(validate_geometric(&f.body, tol()), Ok(()), "{what}: tier 3");
    Ok(topo::test_support::pinned_volume("a volume", &f.body, tol()).volume)
}

fn is_reach(e: &BlendError) -> bool {
    matches!(e, BlendError::FaceClearance { .. })
}

/// [`drum`]'s convex top rim, at its vertex `(1, 2)`.
const DRUM_TOP: usize = 2;

/// The solid drum `ρ ≤ 1`, `y ∈ [0, 2]` about `y`, at `T`.
fn drum<T: geom_core::Decide + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>>()
-> RevolvedBody<T> {
    keyed::revolved_about_y_at::<T>(
        corners(&[(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.0, 2.0)]),
        Revolution::Full,
        tol(),
    )
}

/// `drum` less `b`, with the drum's top rim as the cut keeps it.
fn subtract<
    T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>(
    drum: RevolvedBody<T>,
    b: Body<T>,
) -> (AtRestBody<T>, Vec<EdgeKey>) {
    let t = tol();
    let top = drum.rim(0, DRUM_TOP);
    let a = topo::test_support::finished("drum", drum.into_body(), t);
    let b = topo::test_support::finished("void", b, t);
    let made = RealizedBody::of(topo::subtract(&a, &b, t).expect("the cut succeeds"))
        .expect("the cut leaves material");
    let rim = made.a_rim(&top);
    (
        topo::test_support::finished("the cut drum", made.into_body(), t),
        rim,
    )
}

/// The drum with a sealed `0.1` box void at `x ∈ [x0, x0 + 0.1]`,
/// `y ∈ [y0, y0 + 0.1]`, `z ∈ [−0.05, 0.05]`: four of its walls are
/// planes parallel to the rim band's axis.
fn drum_with_box_void<
    T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>(
    x0: f64,
    y0: f64,
) -> (AtRestBody<T>, Vec<EdgeKey>) {
    let void =
        sweep::test_support::brick::<T>((x0, x0 + 0.1), (y0, y0 + 0.1), (-0.05, 0.05), tol());
    subtract(drum::<T>(), void)
}

/// The spandrel a convex rim fillet of radius `r` removes at outer
/// radius `big` (Pappus).
fn rim_removed(big: f64, r: f64) -> f64 {
    let pi = std::f64::consts::PI;
    let area = r * r * (1.0 - pi / 4.0);
    let off = r * (10.0 - 3.0 * pi) / (3.0 * (4.0 - pi));
    2.0 * pi * (big - off) * area
}

/// The void's far corner placed on the 45° ray from the band's ball
/// centre `(0.7, 1.7)`, `r − gap` from it: inside the ball, so `gap`
/// clear of the material the band removes.
fn just_clear(gap: f64) -> (f64, f64) {
    let d = (0.3 - gap) / 2f64.sqrt();
    let (rho, y) = (0.7 + d, 1.7 + d);
    ((rho * rho - 0.05 * 0.05).sqrt() - 0.1, y - 0.1)
}

/// The drum's convex top rim (`r = 0.3`) refuses a void whose corner
/// lies in the material it removes, and builds — at the exact volume —
/// with the void deep inside or `1e-2` and `1e-4` clear of it.
#[test]
fn a_convex_rim_refuses_a_void_in_its_material_and_builds_beside_one_just_clear() {
    let r = 0.3;
    let (body, edges) = drum_with_box_void::<f64>(0.85, 1.85);
    let e = built("interfering", &body, &edges, r).expect_err("the band cuts the void");
    assert!(is_reach(&e), "interfering: refused by the reach: {e:?}");
    let want = 2.0 * std::f64::consts::PI - 1e-3 - rim_removed(1.0, r);
    for (what, (x0, y0)) in [
        ("deep", (0.4, 1.0)),
        ("1e-2 clear", just_clear(1e-2)),
        ("1e-4 clear", just_clear(1e-4)),
    ] {
        let (body, edges) = drum_with_box_void::<f64>(x0, y0);
        let v = built(what, &body, &edges, r).unwrap_or_else(|e| panic!("{what}: clear: {e:?}"));
        assert!((v - want).abs() < 1e-9, "{what}: V {v}, want {want}");
    }
}

/// The meter's verdict on the rim at `f64` and at `Interval`, for one
/// body built at both scalars.
fn verdicts(
    (f, fe): &(AtRestBody<f64>, Vec<EdgeKey>),
    (i, ie): &(AtRestBody<Interval>, Vec<EdgeKey>),
    r: f64,
) -> (Result<(), BlendError>, Result<(), BlendError>) {
    assert_eq!(fe.len(), ie.len(), "the rim at both scalars");
    let (fe, ie) = (fe.clone(), ie.clone());
    let at_f64 = band_reach(
        &BlendRequest {
            body: f,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(fe),
            size: geom_core::Size::fixture(r),
        },
        (band(), tol()),
    );
    let at_interval = band_reach(
        &BlendRequest {
            body: i,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(ie),
            size: geom_core::Size::fixture(iv(r)),
        },
        (band(), tol()),
    );
    (at_f64, at_interval)
}

/// **Planes parallel to the band's axis, at both scalars.** The box
/// void's walls have `n·a = 0` in the rim band's sheet, which once made
/// the plane's sheet form `0/|0|` — NaN at f64, which `max` dropped, and
/// the poison interval at `Interval`, which refused every clear body
/// `Escalated(Invalid)`. Both scalars refuse the interfering void and
/// pass the three clear ones.
#[test]
fn planes_parallel_to_a_circular_band_meter_alike_at_both_scalars() {
    let (xb, yb) = just_clear(1e-2);
    for (what, x0, y0, refuses) in [
        ("interfering", 0.85, 1.85, true),
        ("deep", 0.4, 1.0, false),
        ("1e-2 clear", xb, yb, false),
        ("clear, in the reach's box", 0.55, 1.75, false),
    ] {
        let (f, i) = verdicts(
            &drum_with_box_void::<f64>(x0, y0),
            &drum_with_box_void::<Interval>(x0, y0),
            0.3,
        );
        for (scalar, v) in [("f64", &f), ("Interval", &i)] {
            match (refuses, v) {
                (true, Err(e)) => assert!(is_reach(e), "{what} at {scalar}: {e:?}"),
                (false, Ok(())) => {}
                _ => panic!("{what} at {scalar}: refuses {refuses}, got {v:?}"),
            }
        }
    }
}

/// **A sphere off the band's axis, at both scalars**: a ball void of
/// radius `0.05` beside the rim, its sheet slack its centre's distance
/// from the axis. On the 45° ray from the band's ball centre at `0.283`
/// it reaches the material by `0.033` and refuses; at `0.24` it is
/// `0.01` clear and passes.
#[test]
fn a_sphere_off_a_circular_band_s_axis_meters_alike_at_both_scalars() {
    for (what, d, refuses) in [("reaching", 0.2828, true), ("0.01 clear", 0.24, false)] {
        let k = d / 2f64.sqrt();
        let c = (0.7 + k, 1.7 + k, 0.0);
        let f = subtract(
            drum::<f64>(),
            sweep::test_support::ball_poled_z_at(0.05, Vec3::new(c.0, c.1, c.2), tol()),
        );
        let i = subtract(
            drum::<Interval>(),
            sweep::test_support::ball_poled_z_at(
                iv(0.05),
                Vec3::new(iv(c.0), iv(c.1), iv(c.2)),
                tol(),
            ),
        );
        let (f, i) = verdicts(&f, &i, 0.3);
        for (scalar, v) in [("f64", &f), ("Interval", &i)] {
            match (refuses, v) {
                (true, Err(e)) => assert!(is_reach(e), "{what} at {scalar}: {e:?}"),
                (false, Ok(())) => {}
                _ => panic!("{what} at {scalar}: refuses {refuses}, got {v:?}"),
            }
        }
    }
}

/// **A concave boss foot beside a wall hovering `0.05` over the
/// plate**, a second solid, so no boundary feature on the plate shows
/// it and only the reach can. At that height the band reaches
/// `ρ = 0.5677`: it reaches the wall `0.05` and `0.06` off the boss, which the
/// fillet says, and of the wall `0.075` and `0.1` off it nothing is said.
#[test]
fn a_concave_boss_foot_reads_a_hovering_wall_in_its_reach() {
    let r = 0.2;
    for (gap, want) in [
        (0.05, Said::Overlap),
        (0.06, Said::Overlap),
        (0.075, Said::Clear),
        (0.1, Said::Clear),
    ] {
        let plate = brick(Point3::new(-3.0, -3.0, 0.0), Point3::new(3.0, 3.0, 1.0));
        let boss = rod(Point2::new(0.0, 0.0), 0.5, 0.5, 2.0);
        let wall = brick(
            Point3::new(0.5 + gap, -1.0, 1.05),
            Point3::new(0.9 + gap, 1.0, 2.5),
        );
        let plate = finished("the plate", plate, tol());
        let body = fuse(&fuse(&plate, &boss), &wall);
        let foot = edges_with_corners(&body, |p| {
            (p.z - 1.0).abs() < 1e-9 && (p.x.hypot(p.y) - 0.5).abs() < 1e-9
        });
        let f = fillet_edges(&body, &foot, r, tol())
            .unwrap_or_else(|e| panic!("gap {gap}: another solid refuses nothing: {:?}", e.error));
        assert_eq!(
            validate_geometric(&f.body, tol()),
            Ok(()),
            "gap {gap}: tier 3"
        );
        assert_eq!(said(&f.made), want, "gap {gap}: {:?}", f.made);
    }
}

/// **A ledge's convex and concave edges, requested together**: two
/// chains apart, sharing the ledge as a support. The meter clears them
/// while the two trimlines stay apart (`r < 0.5` on a ledge `1` wide)
/// and refuses from `r = 0.5`, naming the other band by its edge, since
/// that band has no face yet.
#[test]
fn a_ledge_s_two_bands_meter_each_other_until_their_trimlines_meet() {
    let p = |x: f64, y: f64| Point2::new(x, y);
    let body = crate::common::cavity::prism(
        &[
            p(0.0, 0.0),
            p(3.0, 0.0),
            p(3.0, 2.0),
            p(1.0, 2.0),
            p(1.0, 1.0),
            p(0.0, 1.0),
        ],
        0.0,
        4.0,
    );
    let mut both = edges_with_corners(&body, |q| (q.y - 1.0).abs() < 1e-9 && q.x.abs() < 1e-9);
    both.extend(edges_with_corners(&body, |q| {
        (q.y - 1.0).abs() < 1e-9 && (q.x - 1.0).abs() < 1e-9
    }));
    assert_eq!(both.len(), 2, "the ledge's two edges");
    for (r, refuses) in [(0.3, false), (0.49, false), (0.5, true), (0.6, true)] {
        let req = BlendRequest {
            body: &body,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(both.clone()),
            size: geom_core::Size::fixture(r),
        };
        match (refuses, band_reach(&req, (band(), tol()))) {
            (true, Err(BlendError::FaceClearance { at, .. })) => {
                assert!(
                    matches!(at, EntityId::Edge(_)),
                    "r {r}: names the band: {at:?}"
                )
            }
            (false, Ok(())) => {}
            (_, out) => panic!("r {r}: refuses {refuses}, got {out:?}"),
        }
    }
}

/// **Two boss feet whose bands meet on the plate**, requested together:
/// each band is metered against the other's reach, which has no face yet.
/// `10 mm` into each other no cell clears them, and the refusal says the
/// floor. Where they just touch, along one point, the reading ends out of
/// cells and names the cap, though no more would certify them: a miss, as
/// a wall that just touches a band is
/// (`work/scalar/a-wall-shallow-in-a-band-is-told-as-the-cap-at-some-depths.md`).
/// `10 µm` apart they are clear.
#[test]
fn two_boss_feet_meter_each_other_and_say_which_stop_they_met() {
    // Pinned red at ε 1e-6, where the feet's exact touch escalates their
    // clearance inside the band and is told neither stop. Red there since
    // PR 10835 added the row
    // (`work/scalar/a-wall-shallow-in-a-band-is-told-as-the-cap-at-some-depths.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &[1e-6],
        "two boss feet touching at ε 1e-6",
        &[
            "gap 0: Escalated { site: Chain, decision: FaceClearance",
            "margin: MarginDiag(Value(-4.100096529402464e-6",
            "predicate: Some(\"sweep::BlendDecision::FaceClearance\")",
        ],
        two_boss_feet_say_which_stop_they_met,
    );
}

fn two_boss_feet_say_which_stop_they_met() {
    let r = 0.2;
    for (gap, said) in [(-1e-2, "the floor"), (0.0, "the cap"), (1e-5, "clear")] {
        let d = 2.0 * (0.5 + r) + gap;
        let plate = brick(Point3::new(-3.0, -3.0, 0.0), Point3::new(3.0, 3.0, 1.0));
        let plate = finished("the plate", plate, tol());
        let boss = |x: f64| rod(Point2::new(x, 0.0), 0.5, 0.5, 2.0);
        let body = fuse(&fuse(&plate, &boss(0.0)), &boss(d));
        let foot = |x: f64| {
            edges_with_corners(&body, |p| {
                (p.z - 1.0).abs() < 1e-9 && ((p.x - x).hypot(p.y) - 0.5).abs() < 1e-9
            })
        };
        let both: Vec<EdgeKey> = foot(0.0).into_iter().chain(foot(d)).collect();
        let req = BlendRequest {
            body: &body,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(both),
            size: geom_core::Size::fixture(r),
        };
        let told = match band_reach(&req, (band(), tol())) {
            Ok(()) => "clear",
            Err(BlendError::ReachSpent {
                at: EntityId::Edge(_),
                ..
            }) => "the cap",
            Err(BlendError::FaceClearance {
                at: EntityId::Edge(_),
                bounded: true,
                ..
            }) => "the floor",
            Err(e) => panic!("gap {gap}: {e:?}"),
        };
        assert_eq!(told, said, "gap {gap}");
    }
}

/// A prism over a bulge loop, `z ∈ [z0, z1]`.
fn bulged(pts: Vec<(Point2<f64>, f64)>, z0: f64, z1: f64) -> Body<f64> {
    use profile::{Profile, test_support::bulge_loop};
    use sweep::{ExtrudeSide, Extrusion, extrude};
    let _n = pts.len();
    let lp = bulge_loop(pts);
    let profile = Profile::new(crate::common::cavity::sketch_at(z0), vec![lp])
        .validate(tol())
        .expect("the profile");
    extrude(
        &profile,
        Extrusion::straight(z1 - z0, ExtrudeSide::Along),
        tol(),
    )
    .expect("the extrusion")
    .body
    .into_body()
}

/// **A straight link running into a junction ends its window at the
/// section it shares with the next link** — an obround boss's top rim,
/// at a line-to-arc junction, and a rounded block's. The face the
/// window runs into there is the next link's mate, tangent to the spine,
/// so it ends nothing; the section plane through the junction, normal
/// to the spine, does. Both rims read clear, a post standing off the
/// boss included.
#[test]
fn a_spine_into_a_junction_ends_its_window_at_the_shared_section() {
    let p = |x: f64, y: f64| Point2::new(x, y);
    let plate = brick(Point3::new(-6.0, -3.0, 0.0), Point3::new(6.0, 3.0, 1.0));
    let obround = bulged(
        vec![
            (p(-1.0, -1.0), 0.0),
            (p(1.0, -1.0), 1.0),
            (p(1.0, 1.0), 0.0),
            (p(-1.0, 1.0), 1.0),
        ],
        0.5,
        2.0,
    );
    let post = brick(Point3::new(3.5, 0.8, 0.5), Point3::new(4.0, 1.2, 2.5));
    let plate = finished("the plate", plate, tol());
    let boss = fuse(&fuse(&plate, &obround), &post);
    let rim = edges_with_corners(&boss, |q| (q.z - 2.0).abs() < 1e-9 && q.x.abs() < 2.5);
    let b = (std::f64::consts::PI / 8.0).tan();
    let block = bulged(
        vec![
            (p(1.0, 0.0), 0.0),
            (p(5.0, 0.0), b),
            (p(6.0, 1.0), 0.0),
            (p(6.0, 5.0), b),
            (p(5.0, 6.0), 0.0),
            (p(1.0, 6.0), b),
            (p(0.0, 5.0), 0.0),
            (p(0.0, 1.0), b),
        ],
        0.0,
        2.0,
    );
    let block_rim = edges_with_corners(&block, |q| (q.z - 2.0).abs() < 1e-9);
    for (what, body, edges) in [
        ("obround", &*boss, rim),
        ("rounded block", &block, block_rim),
    ] {
        assert!(!edges.is_empty(), "{what}: its rim");
        let req = BlendRequest {
            body,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(edges),
            size: geom_core::Size::fixture(0.2),
        };
        band_reach(&req, (band(), tol())).unwrap_or_else(|e| {
            panic!("{what}: the junction's section ends the window, got {e:?}")
        });
    }
}

/// **An open arc link is read over its own arc**, ending in the plane of
/// each face it runs into: a D-boss's flat `x = 0.5` and a 120° segment
/// boss's flat `y = −0.5`, on the reach's boundary, are not metered, and
/// a post past the flat clears wherever it stands, on the arc's circle
/// or off it. A void under the arc itself is in the band and refuses.
#[test]
fn an_open_arc_links_reach_is_its_own_arc() {
    let plate = || brick(Point3::new(-3.0, -3.0, 0.0), Point3::new(3.0, 3.0, 1.0));
    let arc_of = |b: &Body<f64>| -> Vec<topo::EdgeKey> {
        edges_with_corners(b, |q| {
            (q.z - 2.0).abs() < 1e-9 && (q.x.hypot(q.y) - 1.0).abs() < 1e-9
        })
        .into_iter()
        .filter(|k| {
            let e = b.get_edge(*k).expect("the edge");
            let c = b.get_curve_geom(e.curve).expect("its curve");
            matches!(
                c.certified().expect("certified").carrier(),
                geom::Curve3::Circle(..)
            )
        })
        .collect()
    };
    let d_boss = cut(
        "flat",
        &rod(Point2::new(0.0, 0.0), 1.0, 0.5, 2.0),
        &brick(Point3::new(0.5, -2.0, 0.0), Point3::new(2.0, 2.0, 3.0)),
    );
    let segment = cut(
        "flat",
        &rod(Point2::new(0.0, 0.0), 1.0, 0.5, 2.0),
        &brick(Point3::new(-2.0, -0.5, 0.0), Point3::new(2.0, 2.0, 3.0)),
    );
    let reach = |body: &Body<f64>, what: &str| {
        let req = BlendRequest {
            body,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(arc_of(body)),
            size: geom_core::Size::fixture(0.2),
        };
        assert!(!req.meets.is_empty(), "{what}: the arc");
        band_reach(&req, (band(), tol()))
    };
    for (what, boss, ((x0, y0), (x1, y1))) in [
        (
            "D boss, post on the circle",
            &d_boss,
            ((0.85, -0.1), (1.15, 0.1)),
        ),
        (
            "D boss, post off the circle",
            &d_boss,
            ((1.3, -0.1), (1.6, 0.1)),
        ),
        (
            "segment, post across the circle",
            &segment,
            ((-0.1, 0.85), (0.1, 1.15)),
        ),
        (
            "segment, post off the circle",
            &segment,
            ((-0.1, 1.5), (0.1, 1.8)),
        ),
    ] {
        let body = fuse(
            &fuse(&finished("the plate", plate(), tol()), boss),
            &brick(Point3::new(x0, y0, 0.5), Point3::new(x1, y1, 2.5)),
        );
        reach(&body, what).unwrap_or_else(|e| panic!("{what}: clear of the arc, got {e:?}"));
    }
    // Under the arc's middle, outside the ball at `(0.8, 1.8)` in its
    // own meridian.
    for (what, boss, lo, hi) in [
        (
            "D boss, void under the arc",
            &d_boss,
            Point3::new(-0.985, -0.01, 1.96),
            Point3::new(-0.96, 0.01, 1.98),
        ),
        (
            "segment, void under the arc",
            &segment,
            Point3::new(-0.01, -0.985, 1.96),
            Point3::new(0.01, -0.96, 1.98),
        ),
    ] {
        let hollow = cut(what, boss, &brick(lo, hi));
        let e = reach(&hollow, what).expect_err("the void stands in the band");
        assert!(
            matches!(
                e,
                BlendError::FaceClearance { .. } | BlendError::FaceClearanceUncertified { .. }
            ),
            "{what}: got {e:?}"
        );
    }
}
