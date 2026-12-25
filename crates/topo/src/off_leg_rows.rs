//! **Only what may lie on a path's own circle counts against it**
//! ([`region::meetings`]): what an edge is read across cuts the torus in
//! the leg's circle and one other, and an edge that touches the other sets
//! no path aside.
//!
//! Every face here is cut by the plane `x = c`, so a point's side is read
//! off its own coordinates.

use super::*;
use crate::entity::{EdgeKey, LoopKey};
use crate::ray_walk::RayFault;
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use slotmap::KeyData;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

/// The torus `(big, small)` about `z`.
#[derive(Clone, Copy, Debug)]
struct Ring {
    big: f64,
    small: f64,
}

impl Ring {
    fn rho(self, v: f64) -> f64 {
        self.big + self.small * v.cos()
    }

    fn at(self, u: f64, v: f64) -> Point3<f64> {
        let rho = self.rho(v);
        Point3::new(rho * u.cos(), rho * u.sin(), self.small * v.sin())
    }

    /// How far `p` is outside the tube.
    fn off(self, p: Point3<f64>) -> f64 {
        (p.x.hypot(p.y) - self.big).hypot(p.z) - self.small
    }

    fn fixture(self) -> geom::RingTorus<f64> {
        geom::RingTorus::fixture(self.big, self.small, geom_core::Tol::witness())
    }

    fn region(self, edges: Vec<Edge<f64>>) -> TorusFaceRegion<f64> {
        super::tests::region(self.big, self.small, edges)
    }

    fn foot(self, region: &TorusFaceRegion<f64>, (u, v): (f64, f64)) -> QueryFoot<f64> {
        QueryFoot::read(region.charted.surface(), self.at(u, v), band())
    }

    fn parallel(self, v: f64, us: (f64, f64), forward: bool, key: u64) -> Edge<f64> {
        let centre = Point3::new(0.0, 0.0, self.small * v.sin());
        circle(
            (centre, Vec3::unit_z(), Vec3::unit_x()),
            self.rho(v),
            us,
            forward,
            key,
        )
    }

    fn meridian(self, u: f64, vs: (f64, f64), forward: bool, key: u64) -> Edge<f64> {
        let out = Vec3::new(u.cos(), u.sin(), 0.0);
        let centre = Point3::origin() + out * self.big;
        circle(
            (centre, out.cross(Vec3::unit_z()), out),
            self.small,
            vs,
            forward,
            key,
        )
    }

    /// The oval that the plane `x = c`, `c < big − small`, cuts at `y > 0`
    /// or `y < 0`, over the tube angles `vs`, run with them or back.
    fn oval(self, (c, above): (f64, bool), vs: (f64, f64), forward: bool, key: u64) -> Edge<f64> {
        // `y` runs along `axis × u_ref`, and the parameter is the tube
        // angle about `axis`.
        let up = if above { 1.0 } else { -1.0 };
        let axis = Vec3::unit_z() * up;
        let carrier = geom::Curve3::Spiric {
            frame: geom::Frame::new(Point3::origin(), axis, Vec3::unit_x()),
            ring: self.fixture(),
            offset: c,
        };
        let (span, forward) = if above {
            (vs, forward)
        } else {
            ((-vs.1, -vs.0), !forward)
        };
        let e = edge(carrier, span, forward, key);
        let start = e.at(if above { e.t0 } else { e.t1 });
        let y = (self.rho(vs.0).powi(2) - c * c).sqrt() * up;
        let want = Point3::new(c, y, self.small * vs.0.sin());
        assert!((start - want).norm() < 1e-12, "{start:?} for {want:?}");
        e
    }

    /// The section by the plane `x = c`, `big − small < c`, from its lowest
    /// `z` at `y = 0` to its greatest `y` at `z = 0`, as the cubic spline
    /// through `pieces + 1` of its points, close together at the first. The
    /// pieces there are as short as the kernel's own fit of a section has them,
    /// the whole of the first within the band of a plane it touches.
    fn section(self, c: f64, pieces: u32, key: u64) -> Edge<f64> {
        // The point `s` from `(c, 0, 0)` in the plane at the angle `psi`
        // from `y`.
        let point = |psi: f64| {
            let (sin, cos) = psi.sin_cos();
            let at = |s: f64| Point3::new(c, s * cos, s * sin);
            let (mut lo, mut hi) = (0.0, self.big + self.small);
            for _ in 0..80 {
                let mid = 0.5 * (lo + hi);
                if self.off(at(mid)) < 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            at(0.5 * (lo + hi))
        };
        let points: Vec<_> = (0..=pieces)
            .map(|k| (f64::from(k) / f64::from(pieces)).powf(1.5))
            .map(|s| point(FRAC_PI_2 * (s - 1.0)))
            .collect();
        let net = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
        for k in 0..1000 {
            let q = net.eval(f64::from(k) / 999.0);
            let off = self.off(q).abs();
            assert!(off < 0.5 * ZERO, "the section stands {off:e} off its torus");
        }
        edge(geom::Curve3::Nurbs(net.into()), (0.0, 1.0), true, key)
    }

    /// The face `x > c`, `y > 0`, `z < 0`, for a plane that cuts one oval:
    /// the section, the outer equator and the meridian `u = 0`.
    fn quarter(self, c: f64, pieces: u32) -> TorusFaceRegion<f64> {
        let far = (c / (self.big + self.small)).acos();
        let low = -((c - self.big) / self.small).acos();
        self.region(vec![
            self.section(c, pieces, 1),
            self.parallel(0.0, (0.0, far), false, 2),
            self.meridian(0.0, (low, 0.0), false, 3),
        ])
    }

    /// The edges of the face `x > c`, `v` in `vs`, for a plane that cuts two
    /// ovals; run backward they bound the rest of the torus.
    fn strip(self, c: f64, vs: (f64, f64), forward: bool) -> Vec<Edge<f64>> {
        let half = |v: f64| (c / self.rho(v)).acos();
        let (low, high) = (half(vs.0), half(vs.1));
        vec![
            self.parallel(vs.0, (-low, low), forward, 1),
            self.oval((c, true), vs, forward, 2),
            self.parallel(vs.1, (-high, high), !forward, 3),
            self.oval((c, false), vs, !forward, 4),
        ]
    }

    /// The patch `us × vs`, or run backward the rest of the torus.
    fn patch(self, us: (f64, f64), vs: (f64, f64), forward: bool) -> Vec<Edge<f64>> {
        vec![
            self.parallel(vs.0, us, forward, 5),
            self.meridian(us.1, vs, forward, 6),
            self.parallel(vs.1, us, !forward, 7),
            self.meridian(us.0, vs, !forward, 8),
        ]
    }
}

fn edge(carrier: geom::Curve3<f64>, (t0, t1): (f64, f64), forward: bool, key: u64) -> Edge<f64> {
    let turn = match carrier {
        geom::Curve3::Nurbs(_) => None,
        _ => region::fixture_turn(t0, t1),
    };
    RegionEdge {
        edge: EdgeKey::from(KeyData::from_ffi(key)),
        r#loop: LoopKey::default(),
        cycle: 0,
        carrier,
        t0,
        t1,
        turn,
        forward,
        slit: false,
        covered: Default::default(),
    }
}

fn circle(
    (centre, axis, seam): (Point3<f64>, Vec3<f64>, Vec3<f64>),
    radius: f64,
    span: (f64, f64),
    forward: bool,
    key: u64,
) -> Edge<f64> {
    let circle = geom::Curve3::circle(centre, axis, geom_core::Size::fixture(radius), seam);
    edge(circle, span, forward, key)
}

const FAT: Ring = Ring {
    big: 2.0,
    small: 1.0,
};
const THIN: Ring = Ring {
    big: 2.0,
    small: 0.5,
};

/// The plane whose lowest corner's parallel and that parallel's mirror are
/// the two circles one sphere square to the torus cuts: `ρ = c` there, and
/// the tangent plane passes the torus's centre.
fn mirrored(ring: Ring) -> (f64, f64) {
    let c = (ring.big.powi(2) - ring.small.powi(2)) / ring.big;
    (c, ((c - ring.big) / ring.small).acos())
}

/// **An edge that ends tangent to a leg's mirror is no meeting of the
/// leg.** The [`Ring::quarter`] cut at [`mirrored`]'s plane, asked at the
/// mirror of its corner across `z = 0`: every meridian path runs along the
/// face's own meridian, and the parallel is read against the section by a
/// sphere that the section leaves tangent at the corner, on the mirror.
/// The point is outside, and answers so.
#[test]
fn an_edge_ending_tangent_to_a_legs_mirror_sets_no_path_aside() {
    for ring in [FAT, THIN] {
        let (c, v) = mirrored(ring);
        let region = ring.quarter(c, 2400);
        assert_eq!(
            region.contains(ring.at(0.0, v), band()),
            Ok(Some(false)),
            "{ring:?}"
        );
        for forward in [true, false] {
            let leg = region
                .parallel(ring.foot(&region, (0.0, v)), forward)
                .unwrap();
            let (met, unread) =
                region::meetings_alone(&region, &region::uncovered(&region.edges[0]), &leg, band())
                    .unwrap();
            assert!(met.is_empty() && unread.is_empty(), "{met:?}, {unread:?}");
        }
    }
}

/// **It counts again on the circle it touches.** The parallel through the
/// corner itself, and those `0.5`, `3` and `30` zero bands up the tube from
/// it: the section is tangent to the leg, or within the band of being so,
/// or crosses it close by. None reads as no meeting.
#[test]
fn an_edge_ending_tangent_to_the_leg_still_counts() {
    for ring in [FAT, THIN] {
        let (c, v) = mirrored(ring);
        let region = ring.quarter(c, 2400);
        for up in [0.0, 0.5, 3.0, 30.0] {
            // From half a turn round, clear of the leg's own start.
            let at = (PI, -v + up * ZERO / ring.small);
            let leg = region.parallel(ring.foot(&region, at), true).unwrap();
            let read =
                region::meetings_alone(&region, &region::uncovered(&region.edges[0]), &leg, band());
            let lost = matches!(&read, Ok((met, unread)) if met.is_empty() && unread.is_empty());
            assert!(!lost, "{ring:?}, {up} up: {read:?}");
        }
    }
}

/// **A window that reaches both circles still counts.** An edge of one
/// polynomial piece runs beside the leg's mirror, five zero bands from it at
/// the far end, so that what is undecided is the edge from end to end. Over
/// one radian all of that is off the leg, and the edge is no meeting. Over
/// two it reaches as far as the leg stands from its mirror, and counts.
#[test]
fn a_window_reaching_both_circles_still_counts() {
    let v = mirrored(FAT).1;
    for (long, dropped) in [(1.0, true), (2.0, false)] {
        let points: Vec<_> = (0..=12)
            .map(|i| f64::from(i) / 12.0)
            .map(|s| FAT.at(long * s, -v + 5.0 * ZERO * s * s))
            .collect();
        let net = geom::NurbsCurve3::interpolate(&points, 12).unwrap();
        let carrier = geom::Curve3::Nurbs(net.into());
        let region = FAT.region(vec![edge(carrier, (0.0, 1.0), true, 1)]);
        let leg = region
            .parallel(FAT.foot(&region, (PI + 1.5, v)), true)
            .unwrap();
        let (met, unread) =
            region::meetings_alone(&region, &region::uncovered(&region.edges[0]), &leg, band())
                .unwrap();
        assert!(met.is_empty(), "{met:?}");
        assert_eq!(unread.is_empty(), dropped, "{long} rad: {unread:?}");
    }
}

/// **A leg that touches an edge's plane on its other oval does not meet
/// the edge**, and does on its own. The plane `x = 1` cuts two ovals, and
/// the meridian plane at `cos u = 1/2.5` touches each at the outer equator.
#[test]
fn a_touch_on_the_other_oval_is_no_meeting() {
    let u = (1.0_f64 / THIN.rho(0.0)).acos();
    for above in [true, false] {
        let region = THIN.region(vec![THIN.oval((1.0, above), (-2.5, 2.5), true, 1)]);
        for (at, own) in [(u, above), (-u, !above)] {
            let leg = region
                .meridian(THIN.foot(&region, (at, 2.0)), true)
                .unwrap();
            let (met, unread) =
                region::meetings_alone(&region, &region::uncovered(&region.edges[0]), &leg, band())
                    .unwrap();
            assert!(met.is_empty(), "{met:?}");
            let read = region::read_leg(&region, &leg, band());
            let grazes = matches!(read, Err(RayFault::Graze));
            assert_eq!(grazes, own, "above {above}, at {at}: {read:?}");
            assert_eq!(
                unread.is_empty(),
                !own,
                "above {above}, at {at}: {unread:?}"
            );
        }
    }
}

/// **A touch where the two ovals all but meet still counts.** The plane is
/// moved toward the figure-eight's, so that the inner equator touches it
/// `0`, `0.5`, `3` and `30` zero bands from the ovals' dividing line: the
/// reach of the touch holds both sides. A tenth of a metre off, it does not.
#[test]
fn a_touch_beside_both_ovals_still_counts() {
    let inner = THIN.rho(PI);
    for (y, dropped) in [
        (0.0, false),
        (0.5, false),
        (3.0, false),
        (30.0, false),
        (1e8, true),
    ] {
        let y = y * ZERO;
        let c = (inner * inner - y * y).sqrt();
        let carrier = geom::Curve3::Spiric {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: THIN.fixture(),
            offset: c,
        };
        let region = THIN.region(vec![edge(carrier, (-2.5, 2.5), true, 1)]);
        // On the side of `y < 0`, the oval the edge is not.
        let at = (-(y / inner).asin(), 1.0);
        let leg = region.meridian(THIN.foot(&region, at), true).unwrap();
        let read =
            region::meetings_alone(&region, &region::uncovered(&region.edges[0]), &leg, band());
        let none = matches!(&read, Ok((met, unread)) if met.is_empty() && unread.is_empty());
        assert_eq!(none, dropped, "{y:e} off the dividing line: {read:?}");
    }
}

/// **A decided closer crossing answers past a touch.** The torus less a
/// [`Ring::strip`] and a patch: the meridian that touches the strip's oval
/// at the outer equator, run back from inside the patch, leaves the patch
/// before it gets there, so the point is out of the face; and from between
/// the two, with nothing before the touch, the path grazes.
#[test]
fn a_closer_crossing_answers_past_a_touch() {
    let u = (1.0_f64 / THIN.rho(0.0)).acos();
    let mut edges = THIN.strip(1.0, (-0.5, 1.0), false);
    edges.extend(THIN.patch((u - 0.3, u + 0.3), (1.6, 2.2), false));
    let region = THIN.region(edges);
    let read = |v: f64| {
        let leg = region.meridian(THIN.foot(&region, (u, v)), false).unwrap();
        region::read_leg(&region, &leg, band())
    };
    assert!(matches!(read(1.9), Ok(false)), "{:?}", read(1.9));
    assert!(matches!(read(1.3), Err(RayFault::Graze)), "{:?}", read(1.3));
}

/// **Which edges a path passed over is on no record of the point's side.**
/// The cull is asked edge by edge under one name, so two points can each
/// have one edge shown clear and cross another, and not the same one. A
/// path runs as an attempt of [`region::walk`], and the walk's record is the
/// side alone: of all these points, inside and out, those on one side leave
/// one record, though the paths that answered them passed over different
/// edges. Red where a path's own readings reach the walk's record.
#[test]
fn which_edges_a_path_passed_over_is_on_no_record() {
    use geom_core::Sign;
    use geom_core::k_stats::Bracket;
    let mut edges = THIN.patch((0.4, 1.6), (0.4, 1.6), true);
    edges.extend(THIN.patch((0.8, 1.2), (0.8, 1.2), false));
    let region = THIN.region(edges);
    let mut routes = Vec::new();
    let mut sides = Vec::new();
    for at in [0.6, 1.0, 1.4, 2.5]
        .iter()
        .flat_map(|u| [(*u, 0.6), (*u, 1.0), (*u, 1.4)])
    {
        let foot = THIN.foot(&region, at);
        let bracket = Bracket::open();
        let inside = region::walk(&region, foot, &[], band()).unwrap();
        let record = bracket.finish();
        assert!(record.escalations.is_empty(), "{at:?}: {record:?}");
        let [side] = &record.verdicts[..] else {
            panic!("{at:?}: the side, and nothing else: {record:?}");
        };
        assert_eq!(side.sign == Sign::Negative, inside, "{at:?}");
        assert_eq!(side.predicate, TorusRegionRead::Read.erased(), "{at:?}");
        sides.push(inside);
        // The path that answered, its own record: where among its readings an
        // edge is shown clear.
        let route = region::schedule(&region).find_map(|path| {
            let bracket = Bracket::open();
            let read = region::read_path(&region, foot, path, band());
            let route = bracket.finish().verdicts;
            let clear = |v: &geom_core::k_stats::Verdict| {
                v.predicate == TorusRegionRead::Component.erased() && v.sign == Sign::Positive
            };
            read.is_ok()
                .then(|| route.iter().map(clear).collect::<Vec<_>>())
        });
        routes.push(route.unwrap());
    }
    assert!(sides.contains(&true) && sides.contains(&false), "{sides:?}");
    let apart = |k: usize| (0..k).any(|j| sides[j] == sides[k] && routes[j] != routes[k]);
    assert!(
        routes.iter().any(|route| route.contains(&true)),
        "no path passed an edge over: {routes:?}"
    );
    assert!(
        (0..routes.len()).any(apart),
        "every route is one: {routes:?}"
    );
}

/// Whether a point of the torus is in the face.
type Truth = Box<dyn Fn(Point3<f64>) -> bool>;

/// **No side is read wrong.** Faces cut by random planes, one oval and two,
/// some at [`mirrored`]'s plane: the quarter, the strip and the rest of the
/// torus. Each is asked at random points and at the ones that share a
/// circle with a corner or its mirrors, up to 30 zero bands off it. A side
/// is read off the point's coordinates, and any answer is that side; a point
/// within `1e-7` rad of an edge is the boundary pass's, and is not counted.
#[test]
fn faces_cut_by_a_plane_read_no_wrong_side() {
    let mut rng = test_utils::fuzz::start("off_leg_rows::faces_cut_by_a_plane");
    let (mut asked, mut answered, mut inside) = (0, 0, 0);
    for case in 0..test_utils::fuzz::scaled(12) {
        let small = rng.range(0.3, 1.2);
        let ring = Ring { big: 2.0, small };
        let (region, corners, truth): (_, Vec<(f64, f64)>, Truth) = if case % 4 == 0 {
            let c = if case % 8 == 0 {
                mirrored(ring).0
            } else {
                rng.range(2.0 - 0.8 * small, 2.0 + 0.8 * small)
            };
            let far = (c / ring.rho(0.0)).acos();
            let low = -((c - 2.0) / small).acos();
            (
                ring.quarter(c, 1200),
                vec![(0.0, low), (0.0, 0.0), (far, 0.0)],
                Box::new(move |p| p.x > c && p.y > 0.0 && p.z < 0.0),
            )
        } else {
            let c = rng.range(0.1, 0.9) * (2.0 - small);
            let (v0, v1) = (rng.range(-3.0, 0.0), rng.range(0.2, 3.0));
            let forward = case % 2 == 1;
            let half = |v: f64| (c / ring.rho(v)).acos();
            (
                ring.region(ring.strip(c, (v0, v1), forward)),
                [v0, v1]
                    .into_iter()
                    .flat_map(|v| [(half(v), v), (-half(v), v)])
                    .chain([(half(0.0), 0.0), (half(PI), PI)])
                    .collect(),
                Box::new(move |p| {
                    let v = p.z.atan2(p.x.hypot(p.y) - 2.0);
                    (p.x > c && v0 < v && v < v1) == forward
                }),
            )
        };
        for _ in 0..20 {
            let mut at = (rng.range(0.0, TAU), rng.range(0.0, TAU));
            let (u, v) = corners[rng.below(corners.len())];
            let off = [0.0, 0.5, 3.0, 30.0][rng.below(4)] * ZERO;
            let kind = rng.below(4);
            if kind != 0 {
                at.0 = [u, -u, u + PI, PI - u][rng.below(4)] + off;
            }
            if kind != 1 {
                at.1 = [v, -v, PI - v, PI + v][rng.below(4)] + off / small;
            }
            let p = ring.at(at.0, at.1);
            asked += 1;
            if let Ok(Some(side)) = region.contains(p, band()) {
                let near = [(1.0, 0.0), (0.0, 1.0)].into_iter().any(|(du, dv)| {
                    [-1e-7, 1e-7]
                        .into_iter()
                        .any(|d| truth(ring.at(at.0 + du * d, at.1 + dv * d)) != truth(p))
                });
                if near {
                    continue;
                }
                answered += 1;
                inside += usize::from(side);
                assert_eq!(side, truth(p), "case {case}, {ring:?}, {at:?}: {p:?}");
            }
        }
    }
    println!("{answered} of {asked} answered, {inside} of them inside");
    assert!(5 * answered > 4 * asked, "{answered} of {asked} answered");
    assert!(inside > asked / 20, "{inside} of {asked} inside");
}
