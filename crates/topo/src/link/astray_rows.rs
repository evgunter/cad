//! **Directions known within an error** ([`Heading`], [`Dir::along`],
//! [`Dir::held_to`]): what each reading of a direction owes the error, against
//! the true direction, and links of corners whose edges are read off their
//! faces' planes, against the plane that parts the two.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use super::picture::Picture as _;
use super::*;
use geom_brep::LeverSide;
use geom_core::Tol;
use test_utils::fuzz::{self, Rng};

test_utils::gated_to!["crates/topo/src/link.rs", "crates/topo/src/link/"];

type V = Vec3<f64>;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn eps() -> f64 {
    Tol::witness().eps()
}

fn v(x: f64, y: f64, z: f64) -> V {
    V::new(x, y, z)
}

fn unit(rng: &mut Rng) -> V {
    loop {
        let w = v(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        if (0.1..1.0).contains(&w.norm()) {
            return w.normalize();
        }
    }
}

/// `w`'s unit turned by up to `error` any way.
fn off(rng: &mut Rng, w: V, error: f64) -> V {
    let across = w.cross(unit(rng)).normalize();
    (w.normalize() + across * (error * rng.unit())).normalize()
}

fn across(turn: f64, lean: f64) -> Option<DirError<f64>> {
    Some(DirError::Across { turn, lean })
}

/// The far point of `d`.
fn far(d: Dir<f64>) -> V {
    d.sum() / d.spread(LeverSide::Below)
}

fn plain() -> metric::ConeReading<f64> {
    Reading::plain(band()).into()
}

/// **An error that shrinks as the stretch grows is what it is at each
/// stretch**: `area/L² + length/L`, read off a ray a metre long at a tenth of
/// one, whether the reading or the ray is that short.
#[test]
fn an_error_between_tangent_faces_grows_as_its_stretch_falls() {
    let (area, length) = (1e-7, 1e-7);
    let error = Some(DirError::Within { area, length });
    let ray = Dir::row(v(1.0, 0.0, 0.0)).erring(error);
    let held = ray.held_to(v(0.0, 0.0, 1.0));
    let short = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(0.1));
    for d in [ray, held, held.at_extent(short)] {
        let got = d.error_over(0.1).amount();
        let want = area / 0.01 + length / 0.1;
        assert!(got >= want * (1.0 - 1e-12), "{got:e}, not {want:e}");
    }
}

/// **A chord that the errors of its ends could move onto the point does not
/// clear it.**
#[test]
fn a_chord_its_ends_errors_could_move_onto_the_point_does_not_clear_it() {
    let rise = 100.0 * eps();
    let clears = |error: f64, both: bool| {
        let (a, b) = (Dir::row(v(1.0, 0.0, rise)), Dir::row(v(-1.0, 0.0, rise)));
        let b = b.erring(across(error, 0.0));
        let a = if both {
            a.erring(across(error, 0.0))
        } else {
            a
        };
        a.clears(Point3::origin(), b, ArcReach::Near, plain())
            .is_ok()
    };
    for both in [false, true] {
        assert!(clears(eps(), both), "ends known well");
        assert!(!clears(3.0 * rise, both), "ends that could be opposite");
    }
}

/// **How far a ray reaches off a plane holds the true one's reach**, and a
/// point where a chord meets a plane is known to within what its ends'
/// errors, and the plane's, can move it by.
#[test]
fn where_a_chord_meets_a_plane_holds_where_the_true_one_does() {
    let mut rng = fuzz::start("astray_meets");
    let p = Point3::origin();
    let mut met = 0;
    for _ in 0..fuzz::scaled(2_000) {
        let error = rng.log_uniform(1e-9, 1e-2);
        let tilt = [0.0, rng.log_uniform(1e-9, 1e-2)][rng.below(2)];
        let n = unit(&mut rng);
        let true_n = off(&mut rng, n, tilt);
        let [(true_a, a), (true_b, b)] = [0, 1].map(|_| {
            let (reach, w) = (rng.range(0.3, 2.0), unit(&mut rng));
            let read = off(&mut rng, w, error) * reach;
            (w * reach, Dir::row(read).erring(across(error, 0.0)))
        });
        for (w, d) in [(true_a, a), (true_b, b)] {
            assert!(
                d.off_reach(p, n, 0.0) >= n.dot(w).abs() * (1.0 - 1e-12),
                "{w:?} stands {:e} off, read to {:e}",
                n.dot(w),
                d.off_reach(p, n, 0.0)
            );
        }
        let (oa, ob) = (n.dot(far(a)), n.dot(far(b)));
        let sign = |x: f64| {
            if x > 0.0 {
                Sign::Positive
            } else {
                Sign::Negative
            }
        };
        if sign(oa) == sign(ob) {
            assert!(a.meet_to_clear(b, oa, ob).is_none(), "extrapolated");
            continue;
        }
        let plane = Drift::by(tilt * (far(a).norm() + far(b).norm()));
        let Some(x) = a.meet(b, (oa, sign(oa)), (ob, sign(ob)), plane) else {
            continue;
        };
        let (ta, tb) = (true_n.dot(true_a), true_n.dot(true_b));
        let want = true_a + (true_b - true_a) * (ta / (ta - tb));
        let (gap, held) = (
            (far(x) - want).norm(),
            x.drift_any(LeverSide::Below).amount(),
        );
        assert!(
            gap <= held * (1.0 + 1e-9) + 1e-15,
            "{gap:e} from the true meet, read to {held:e}"
        );
        met += 1;
    }
    assert!(met > 0, "no chord met its plane");
}

/// **A ray held to its face's plane, and a sum of two, hold the true ones**:
/// along any way, the two planes' normals among them, neither stands farther
/// from the true one than it says. The true ray leans off the plane by up to
/// what the error allows.
#[test]
fn a_ray_held_to_its_plane_and_a_sum_of_two_hold_the_true_ones() {
    let mut rng = fuzz::start("astray_held");
    for _ in 0..fuzz::scaled(2_000) {
        let turn = rng.log_uniform(1e-8, 1e-3);
        let lean = turn * rng.unit();
        let [(m, t, ray), (m2, t2, ray2)] = [0, 1].map(|_| {
            let m = unit(&mut rng);
            let along = m.cross(unit(&mut rng)).normalize();
            let t = (along + m * (lean * rng.range(-1.0, 1.0))).normalize();
            let read = off(&mut rng, t, turn);
            (m, t, Dir::row(read).erring(across(turn, lean)).held_to(m))
        });
        let (wa, wb) = (rng.range(0.1, 2.0), rng.range(0.1, 2.0));
        let sum = Dir::drawn(ray, wa, ray2, wb).unwrap();
        let cases = [
            ("held", ray, t),
            ("drawn", sum, (t * wa + t2 * wb) / (wa + wb)),
        ];
        for n in [m, m2, unit(&mut rng)] {
            for (what, d, want) in cases {
                let gap = n.dot(far(d) - want).abs();
                let held = d.drift(n, LeverSide::Below).amount();
                assert!(
                    gap <= held * (1.0 + 1e-6) + 1e-15,
                    "{what}: {gap:e}, read to {held:e}"
                );
            }
        }
    }
}

/// **A cut is known no better than the ray that cuts it.**
#[test]
fn a_cut_holds_the_cut_the_true_ray_makes() {
    let m = v(0.0, 0.0, 1.0);
    let (a, b) = (Dir::row(v(1.0, 0.0, 0.0)), Dir::row(v(0.0, 1.0, 0.0)));
    for error in [1e-8, 1e-4] {
        let at = |turn: f64| Dir::row(v((0.7 + turn).cos(), (0.7 + turn).sin(), 0.0));
        let ray = at(error).erring(across(error, 0.0));
        let cut = ray.cut(Point3::origin(), m, (a, b)).unwrap();
        let want = at(0.0).cut(Point3::origin(), m, (a, b)).unwrap();
        let gap = (cut.unit().get() - want.unit().get()).norm();
        let held = cut.error_over(cut.arm().below().length()).amount();
        assert!(gap <= held * (1.0 + 1e-6), "{gap:e} off, read to {held:e}");
    }
}

/// The outward normals of the convex cone over `ring`, its faces between one
/// ray and the next.
fn normals(ring: &[V]) -> Vec<V> {
    let middle = ring.iter().fold(V::zero(), |s, &x| s + x);
    let next = ring.iter().cycle().skip(1);
    ring.iter()
        .zip(next)
        .map(|(a, b)| -(a.cross(*b).normalize()).turned_toward(middle))
        .collect()
}

/// How deep two convex cones overlap, as a sine: the least over every plane
/// that could part them (a face's, or through an edge of each), and negative
/// where one does.
fn depth(a: &[V], b: &[V]) -> f64 {
    let through = a.iter().flat_map(|x| b.iter().map(move |y| x.cross(*y)));
    let through = through.filter(|c| c.norm() > 1e-12);
    let through = through.flat_map(|c| [c.normalize(), -c.normalize()]);
    let faces = normals(a)
        .into_iter()
        .chain(normals(b).into_iter().map(|m| -m));
    let parts = |n: V| {
        let ahead = b.iter().map(|y| n.dot(y.normalize()));
        let behind = a.iter().map(|x| -n.dot(x.normalize()));
        ahead.chain(behind).fold(f64::INFINITY, f64::min)
    };
    -faces
        .chain(through)
        .map(parts)
        .fold(f64::NEG_INFINITY, f64::max)
}

/// How far `b` stands out of the convex cone `a`, as a sine.
fn outside(a: &[V], b: &[V]) -> f64 {
    let faces = normals(a).into_iter();
    faces
        .flat_map(|m| b.iter().map(move |y| m.dot(y.normalize())))
        .fold(f64::NEG_INFINITY, f64::max)
}

/// The corner over `ring`, of material inside it (`solid`) or outside, as its
/// faces' planes read, each up to `tilt` off the true one: an edge is the
/// line that its two planes read share, known as `census::ground` says.
fn corner(
    rng: &mut Rng,
    ring: &[V],
    solid: bool,
    keys: &[EdgeKey],
    tilt: f64,
) -> Result<Vec<TangentPiece<f64>>, TouchUnread> {
    let n = ring.len();
    let planes: Vec<V> = normals(ring)
        .into_iter()
        .map(|m| off(rng, m, tilt))
        .collect();
    let edge = |i: usize| {
        let bound = Bound {
            edge: keys[i],
            line: tilt == 0.0,
            circle: false,
            bend: (tilt == 0.0).then(V::zero),
        };
        let on = EdgeWay {
            edge: keys[i],
            way: Way::Out,
        };
        if tilt == 0.0 {
            return (Dir::row(ring[i]).on_edge(on), bound);
        }
        let c = planes[(i + n - 1) % n].cross(planes[i]);
        let read = c.turned_toward(ring[i]).normalize() * ring[i].norm();
        let lean = 2.0 * tilt;
        let error = across(2.0 * lean / c.norm(), lean);
        (Dir::row(read).erring(error).on_edge(on), bound)
    };
    (0..n)
        .map(|k| {
            let m = if solid { planes[k] } else { -planes[k] };
            let ((mut d0, mut b0), (mut d1, mut b1)) = (edge(k), edge((k + 1) % n));
            if ring[k].cross(ring[(k + 1) % n]).dot(m) < 0.0 {
                (d0, b0, d1, b1) = (d1, b1, d0, b0);
            }
            let fan = TangentFan::Corner {
                d0,
                d1,
                bounds: [b0, b1],
                spur: false,
            };
            let surface = geom::Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), m, m.orthonormal_basis().0),
            };
            let sense = geom_brep::FaceSense::ALONG;
            FaceSector::tangent(surface, sense, m, Point3::origin(), fan, band())
        })
        .collect()
}

/// Three or four rays about `axis`, a convex cone.
fn ring(rng: &mut Rng, axis: V, open: f64) -> Vec<V> {
    let s = axis.cross(unit(rng)).normalize();
    let t = axis.cross(s);
    let n = 3 + rng.below(2);
    (0..n)
        .map(|i| {
            let x = TAU * (i as f64 + rng.range(-0.2, 0.2)) / n as f64;
            let out = s * x.cos() + t * x.sin();
            (axis * open.cos() + out * open.sin()) * rng.range(0.5, 2.0)
        })
        .collect()
}

fn turned_about(w: V, k: V, x: f64) -> V {
    w * x.cos() + k.cross(w) * x.sin() + k * (k.dot(w) * (1.0 - x.cos()))
}

/// **A link of two corners is read as the true corners lie**, whatever their
/// faces and edges read within their errors: a rest is parted by a plane, and
/// a crossing overlaps. Two solids, two voids, and a solid in a void, turned
/// until they touch and a little to either side, their planes up to a
/// thousandth off. Shape 1 (a counterexample search): the seed varies and is
/// logged, and the work scales with the effort dial.
///
/// Red where a side is read without the error of its ray or the tilt of its
/// plane.
#[test]
fn two_corners_read_within_their_errors_are_read_as_they_lie() {
    let mut rng = fuzz::start("astray_corners");
    let mut keys = slotmap::SlotMap::<EdgeKey, ()>::with_key();
    let keys: Vec<EdgeKey> = (0..8).map(|_| keys.insert(())).collect();
    let (mut rest, mut crossing) = ([0_usize; 2], [0_usize; 2]);
    for i in 0..fuzz::scaled(1_500) {
        let (axis, within) = (unit(&mut rng), rng.below(3) == 0);
        let open = rng.range(0.5, 1.3);
        let a = ring(&mut rng, axis, open);
        let (toward, open) = if within {
            (axis, 0.3 * open)
        } else {
            (-axis, rng.range(0.2, 1.3))
        };
        let b = ring(&mut rng, toward, open);
        let deep = |b: &[V]| if within { outside(&a, b) } else { depth(&a, b) };
        if deep(&b) >= 0.0 {
            continue;
        }
        // Turned about a line until they overlap, then back to the touch.
        let about = unit(&mut rng);
        let at = |x: f64| -> Vec<V> { b.iter().map(|&w| turned_about(w, about, x)).collect() };
        let Some(over) = (1..60)
            .map(|s| 0.05 * f64::from(s))
            .find(|&x| deep(&at(x)) > 0.0)
        else {
            continue;
        };
        let (mut lo, mut hi) = (over - 0.05, over);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if deep(&at(mid)) > 0.0 {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let nudge = rng.log_uniform(0.1, 1e6) * eps();
        let nudge = nudge * [1.0, -1.0, 0.0][rng.below(3)];
        let b = at(lo + nudge);
        let true_depth = deep(&b);
        let mut tilt = || {
            if rng.below(2) == 0 {
                0.0
            } else {
                (rng.log_uniform(0.1, 1e6) * eps()).min(1e-3)
            }
        };
        let (ta, tb) = (tilt(), tilt());
        let solids = match (within, rng.below(2)) {
            (true, _) => (false, true),
            (false, 0) => (true, true),
            (false, _) => (false, false),
        };
        let mut link = || {
            let mut pieces = corner(&mut rng, &a, solids.0, &keys[..4], ta)?;
            pieces.extend(corner(&mut rng, &b, solids.1, &keys[4..], tb)?);
            Link::of_tangent(Point3::origin(), pieces)
        };
        let got = link().map(|link| rest::one_material_tangent(&link, band()));
        let astray = usize::from(ta + tb > 0.0);
        match got {
            Ok(TouchVerdict::Rest(_)) => {
                rest[astray] += 1;
                // A ray half a metre long is on a plane within `2ε` of it as a
                // sine, and two of them can part so.
                assert!(
                    true_depth <= 4.0 * eps(),
                    "#{i} {solids:?} rests {true_depth:e} deep, planes {ta:e} and {tb:e} off"
                );
            }
            Ok(TouchVerdict::Crossing) => {
                crossing[astray] += 1;
                assert!(
                    true_depth > 0.0,
                    "#{i} {solids:?} crosses {true_depth:e} deep, planes {ta:e} and {tb:e} off"
                );
            }
            Ok(TouchVerdict::Unread(_)) | Err(_) => {}
        }
    }
    println!("rest {rest:?}, crossing {crossing:?} (exact, within an error)");
    assert!(rest.into_iter().chain(crossing).all(|n| n > 0));
}
