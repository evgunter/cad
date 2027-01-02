//! **A link of tangent sectors** ([`FaceSector::tangent`]): a corner's
//! fan as its departures turn, and [`rest::one_material`] over tangent
//! cones, held to the coincidences the faces keep — a ray off every
//! other plane read, a line edge lying in a planar face read as the
//! planar link reads it, a line along a cylinder's ruling kept, two
//! line edges on one ray kept, and a ray along a sphere's tangent plane,
//! a curve's tangent on a line, or two whole tangent planes on one
//! plane refused; and no other reading of a link takes a tangent one.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom_core::Tol;

use super::*;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance is a band")
}

/// The sector [`FaceSector::tangent`] reads a face as: a cusp corner it
/// keeps as a horn is no sector, and refuses here.
fn sector<T: Decide>(
    surface: geom::Surface<T>,
    sense: geom_brep::FaceSense,
    outward: Vec3<T>,
    apex: Point3<T>,
    fan_of: TangentFan<T>,
    band: Band,
) -> Result<FaceSector<T, Dir<T>>, TouchUnread> {
    match FaceSector::tangent(surface, sense, outward, apex, fan_of, band)? {
        TangentPiece::Sector(sector) => Ok(sector),
        TangentPiece::Horn(_) | TangentPiece::Apex(_) => {
            Err(TouchUnread::Curved(CurvedUnread::Unreadable))
        }
    }
}

impl<T: Real> CornerTurn<T> {
    /// The fan's wedges; `None` for a horn.
    fn fan(self) -> Option<Vec<(Dir<T>, Dir<T>)>> {
        match self {
            Self::Fan(wedges) => Some(wedges),
            Self::Horn => None,
        }
    }
}

/// A tangent plane's reach stated exactly, for a row.
fn ex(l: f64) -> geom_brep::LeverBounds<f64> {
    geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(l))
}

fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

/// `n` distinct edge keys.
fn edges(n: usize) -> Vec<EdgeKey> {
    let mut keys = slotmap::SlotMap::<EdgeKey, ()>::with_key();
    (0..n).map(|_| keys.insert(())).collect()
}

fn plane(n: Vec3<f64>) -> geom::Surface<f64> {
    geom::Surface::Plane {
        frame: geom::Frame::new(
            Point3::origin(),
            n,
            (if n.z.abs() < 0.9 {
                n.cross(v(0.0, 0.0, 1.0))
            } else {
                n.cross(v(1.0, 0.0, 0.0))
            })
            .normalize(),
        ),
    }
}

/// The sphere through the origin with its centre at `(0, 0, c)`, its
/// tangent plane there `z = 0`.
fn sphere(c: f64) -> geom::Surface<f64> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, c), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(c.abs(), geom_core::Tol::witness()),
    }
}

/// The cylinder of radius 1 about the line `x` through `(0, 0, −1)`, its
/// ruling through the origin the `x` axis and its tangent plane there
/// `z = 0`.
fn cylinder() -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, -1.0),
            v(1.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// The bound along `edge`, a line or a curve with no bend.
fn tag(edge: EdgeKey, line: bool) -> Bound<f64> {
    Bound {
        edge,
        line,
        circle: false,
        bend: Some(Vec3::zero()),
    }
}

/// A whole tangent plane `z = 0` of `surface` at the origin, outward
/// `±z`.
fn whole(surface: geom::Surface<f64>, up: bool) -> FaceSector<f64, Dir<f64>> {
    let n = v(0.0, 0.0, if up { 1.0 } else { -1.0 });
    let fan = TangentFan::Inside {
        reach: ex(2.0),
        frame: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
    };
    sector(
        surface,
        geom_brep::FaceSense::ALONG,
        n,
        Point3::origin(),
        fan,
        band(),
    )
    .expect("a whole plane")
}

/// A corner at the origin over `ring` (its rays, around its axis), its
/// material inside it or outside, each face planar unless `curved`
/// names it (by its first ray), each ray along the edge `keys[i]`, a
/// line unless `curves` names it.
fn corner(
    ring: &[Vec3<f64>],
    inside: bool,
    keys: &[EdgeKey],
    curves: &[usize],
) -> Vec<FaceSector<f64, Dir<f64>>> {
    corner_at(Point3::origin(), ring, inside, keys, curves)
}

/// [`corner`] at `p`.
fn corner_at(
    p: Point3<f64>,
    ring: &[Vec3<f64>],
    inside: bool,
    keys: &[EdgeKey],
    curves: &[usize],
) -> Vec<FaceSector<f64, Dir<f64>>> {
    let axis = ring.iter().fold(Vec3::zero(), |s, &r| s + r);
    let n = ring.len();
    (0..n)
        .map(|k| {
            let (a, b) = (k, (k + 1) % n);
            let m = ring[a].cross(ring[b]).normalize();
            let tag = |i: usize| tag(keys[i], !curves.contains(&i));
            let (m, d0, d1, bounds) = if (m.dot(axis) < 0.0) == inside {
                (m, ring[a], ring[b], [tag(a), tag(b)])
            } else {
                (-m, ring[b], ring[a], [tag(b), tag(a)])
            };
            let fan = TangentFan::Corner {
                d0: Dir::row_line(p, d0),
                d1: Dir::row_line(p, d1),
                bounds,
                spur: false,
            };
            sector(plane(m), geom_brep::FaceSense::ALONG, m, p, fan, band())
                .expect("a corner's face")
        })
        .collect()
}

fn read(sectors: Vec<FaceSector<f64, Dir<f64>>>) -> TouchVerdict {
    rest::one_material_tangent(
        &Link::of(Point3::origin(), sectors).expect("a link"),
        band(),
    )
}

/// **A corner's fan turns as its departures do**: one wedge under half
/// a turn; past it, the quarter turns from the first ray, three quarters
/// only where the last ray lies past it; half a turn about the quarter;
/// one direction twice a cusp, refused. Each wedge turns
/// counterclockwise about the normal, under half a turn. Red where a
/// turn reads the other way round, or a cusp builds.
#[test]
fn a_corners_fan_turns_as_its_departures_do() {
    let z = v(0.0, 0.0, 1.0);
    let at = |deg: f64| {
        let t = deg.to_radians();
        v(t.cos(), t.sin(), 0.0) * 2.0
    };
    for (deg, wedges) in [(90.0, 1), (191.0, 3), (300.0, 4), (180.0, 2)] {
        let fan = corner_fan(
            Point3::origin(),
            z,
            (Dir::row(at(0.0)), Dir::row(at(deg))),
            [Some(Vec3::zero()); 2],
            false,
            band(),
        )
        .expect("a fan")
        .fan()
        .expect("a fan");
        assert_eq!(fan.len(), wedges, "{deg}°: {fan:?}");
        for &(a, b) in &fan {
            let (a, b) = (a.unit().get(), b.unit().get());
            assert!(
                a.cross(b).dot(z) > 0.0,
                "{deg}°: ({a:?}, {b:?}) under half a turn"
            );
        }
        let (first, last) = (fan[0].0, fan[wedges - 1].1);
        assert!(
            (first.unit().get() - at(0.0).normalize()).norm() < 1e-12,
            "{deg}°: starts at d0"
        );
        assert!(
            (last.unit().get() - at(deg).normalize()).norm() < 1e-12,
            "{deg}°: ends at d1"
        );
    }
    assert!(
        matches!(
            corner_fan(
                Point3::origin(),
                z,
                (Dir::row(at(0.0)), Dir::row(at(0.0) * 0.5)),
                [Some(Vec3::zero()); 2],
                false,
                band()
            ),
            Err(TouchUnread::Curved(CurvedUnread::Unreadable))
        ),
        "a cusp"
    );
}

/// **A tangent link reads only the coincidences its faces keep**: a
/// corner on a ball's tangent plane rests off the ball and crosses into
/// it; a corner edge along that plane leaves the ball only to second
/// order, the ball bending away from the corner's faces there, and
/// rests, and refuses under a spherical cavity bending up into them;
/// along a cylinder's ruling it lies in the cylinder and reads; a planar corner's line edge lying in a planar
/// face reads as the planar link does; two line edges on one ray of a
/// curved corner read, a curve's tangent on a line refuses; two balls'
/// tangent planes on one plane refuse. Red where a kept coincidence
/// refuses or one only first order reads.
#[test]
fn a_tangent_link_reads_only_the_coincidences_its_faces_keep() {
    use TouchVerdict::{Crossing, Unread};
    let k = edges(8);
    let up = [v(0.3, 0.1, 1.0), v(-0.2, 0.3, 1.0), v(-0.1, -0.4, 1.0)];
    let down = up.map(|r| v(r.x, r.y, -r.z));
    // Off the ball (its material below `z = 0`) and into it.
    let mut off = corner(&up, true, &k, &[]);
    off.push(whole(sphere(-1.0), true));
    assert!(matches!(read(off), TouchVerdict::Rest(_)), "off the ball");
    let mut into = corner(&down, true, &k, &[]);
    into.push(whole(sphere(-1.0), true));
    assert_eq!(read(into), Crossing, "into the ball");
    // One edge along `x`, in the tangent plane.
    let flat = [v(1.0, 0.0, 0.0), v(-0.2, 0.3, 1.0), v(-0.1, -0.4, 1.0)];
    let mut on_ball = corner(&flat, true, &k, &[]);
    on_ball.push(whole(sphere(-1.0), true));
    assert!(
        matches!(read(on_ball), TouchVerdict::Rest(_)),
        "along a ball"
    );
    let mut under_cavity = corner(&flat, true, &k, &[]);
    under_cavity.push(whole(sphere(0.5), false));
    assert_eq!(
        read(under_cavity),
        Unread(TouchUnread::Curved(CurvedUnread::Unreadable)),
        "along a cavity bending up into the corner"
    );
    let mut on_ruling = corner(&flat, true, &k, &[]);
    on_ruling.push(whole(cylinder(), true));
    assert!(
        matches!(read(on_ruling), TouchVerdict::Rest(_)),
        "along a pin's ruling"
    );
    let mut on_floor = corner(&flat, true, &k, &[]);
    on_floor.push(whole(plane(v(0.0, 0.0, 1.0)), true));
    assert!(
        matches!(read(on_floor), TouchVerdict::Rest(_)),
        "along a floor"
    );
    let mut arc_on_floor = corner(&flat, true, &k, &[0]);
    arc_on_floor.push(whole(plane(v(0.0, 0.0, 1.0)), true));
    assert_eq!(
        read(arc_on_floor),
        Unread(TouchUnread::Curved(CurvedUnread::Unreadable)),
        "a curve's tangent along a floor"
    );
    // Two corners on one point, meeting along the ray `x`: edge 0 of
    // the one above, edge 4 of the one below, whose faces are curved.
    // Both lines: kept. Either a curve's tangent: refused.
    let pinch = |below_line: bool, above_line: bool| {
        let above = [v(1.0, 0.0, 0.0), v(-0.2, 0.3, 1.0), v(-0.1, -0.4, 1.0)];
        let below = above.map(|r| v(r.x, r.y, -r.z));
        let curve = |line: bool| if line { vec![] } else { vec![0] };
        let mut s = corner(&above, true, &k, &curve(above_line));
        let mut low = corner(&below, true, &k[4..], &curve(below_line));
        for f in &mut low {
            f.face.surface = cylinder();
            if let Some(t) = f.face.tangent.as_mut() {
                t.plane_exact = false;
            }
        }
        s.extend(low);
        read(s)
    };
    assert!(
        matches!(pinch(true, true), TouchVerdict::Rest(_)),
        "two lines on one ray: {:?}",
        pinch(true, true)
    );
    assert_eq!(
        pinch(false, true),
        Unread(TouchUnread::Curved(CurvedUnread::Unreadable)),
        "a line on a curve's tangent"
    );
    assert_eq!(
        pinch(true, false),
        Unread(TouchUnread::Curved(CurvedUnread::Unreadable)),
        "a curve's tangent on a line"
    );
    // Two balls kissing at the origin, and a ball in a socket.
    for (c, up) in [(1.0, false), (-2.0, true)] {
        let s = vec![whole(sphere(-1.0), true), whole(sphere(c), up)];
        assert_eq!(
            read(s),
            Unread(TouchUnread::Curved(CurvedUnread::Unreadable)),
            "two balls, {c}"
        );
    }
}

/// A ball of radius `r` about `c`, its axis `a`.
fn ball(c: Point3<f64>, r: f64, a: Vec3<f64>) -> geom::Surface<f64> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(c, a, a.cross(v(0.3, -0.7, 0.2)).normalize()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// A sphere face's whole tangent plane at `p`, outward `n`, its fan
/// turned off the carrier's own frame as the census turns it
/// ([`crate::census::carrier_frame`]), out to `reach`.
fn whole_at(
    s: geom::Surface<f64>,
    n: Vec3<f64>,
    p: Point3<f64>,
    reach: f64,
) -> FaceSector<f64, Dir<f64>> {
    let frame = crate::census::carrier_frame(&s).expect("an analytic carrier");
    let fan = TangentFan::Inside {
        reach: ex(reach),
        frame,
    };
    sector(s, geom_brep::FaceSense::ALONG, n, p, fan, band()).expect("a whole plane")
}

fn read_at(p: Point3<f64>, sectors: Vec<FaceSector<f64, Dir<f64>>>) -> TouchVerdict {
    rest::one_material_tangent(&Link::of(p, sectors).expect("a link"), band())
}

/// **A sphere's whole tangent plane at its pole, its axis tilted, reads
/// by its first order**: its fan lies in the plane however the pole
/// rounds. Two balls kissing there, and a ball in a socket, are one
/// plane to first order and refuse, and so do two kissing off the pole,
/// where the frame's first direction stands half off square to the
/// normal; a corner resting shallow on the
/// ball off its material rests. Near the origin and a kilometre off it,
/// at five tilts of the axis. Red where the fan leaves the plane on
/// rounding (a kiss read as a crossing or degenerate, the rest as a
/// crossing).
#[test]
fn a_sphere_poles_whole_plane_reads_by_its_first_order_at_any_tilt() {
    use TouchVerdict::Unread;
    let k = edges(3);
    let mut bad = Vec::new();
    for raw in [
        [1.0, 2.0, 3.0],
        [0.3, -0.9, 0.1],
        [-2.0, 0.5, 7.0],
        [1.0, 1.0, 1.0],
        [0.1, 0.2, -0.97],
    ] {
        let a = v(raw[0], raw[1], raw[2]).normalize();
        let s0 = a.cross(v(0.3, -0.7, 0.2)).normalize();
        let s1 = a.cross(s0);
        for far in [0.0, 1e3] {
            let p = Point3::new(0.3 + far, -0.2 + 2.0 * far, 0.1);
            let r = 0.7;
            // The ball below `p` along `a`, outward `a` at its pole.
            let below = || whole_at(ball(p - a * r, r, a), a, p, 1.0);
            let kiss = whole_at(ball(p + a * r, r, a), -a, p, 1.0);
            let socket = whole_at(ball(p - a * (2.0 * r), 2.0 * r, a), -a, p, 1.0);
            for (what, other) in [("kissing", kiss), ("in a socket", socket)] {
                let got = read_at(p, vec![other, below()]);
                if got != Unread(TouchUnread::Curved(CurvedUnread::Unreadable)) {
                    bad.push(format!("{raw:?} {far}: {what}: {got:?}"));
                }
            }
            // Off the pole, where the frame's first direction is half off
            // square to the normal: the fan is the part of it in the plane.
            // `s0` is the ball's reference direction.
            let n = (s0 * 0.5 + a * 0.8).normalize();
            let (one, two) = (
                whole_at(ball(p - n * r, r, a), n, p, 1.0),
                whole_at(ball(p + n * r, r, a), -n, p, 1.0),
            );
            let got = read_at(p, vec![one, two]);
            if got != Unread(TouchUnread::Curved(CurvedUnread::Unreadable)) {
                bad.push(format!("{raw:?} {far}: kissing off the pole: {got:?}"));
            }
            let ring = [
                s0 * 0.3 + a * 0.05,
                s1 * 0.3 + a * 0.05,
                -(s0 + s1) * 0.2 + a * 0.05,
            ];
            let mut rest = corner_at(p, &ring, true, &k, &[]);
            rest.push(below());
            let got = read_at(p, rest);
            if !matches!(got, TouchVerdict::Rest(_)) {
                bad.push(format!("{raw:?} {far}: a shallow corner: {got:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// **Two whole tangent planes are read one plane each against the
/// other**: a ball's plane out to a hundred metres and another's out to
/// a centimetre, turned off each other by an angle the long fan reads
/// past the band and the short one inside it, refuse in either order.
/// Red where only the first plane's rays are read against the second's.
#[test]
fn two_whole_planes_are_read_one_plane_either_way_round() {
    let (z, x) = (v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0));
    let theta = 3.0 * band().escalate() / 100.0;
    let tilted = (z * theta.cos() + x * theta.sin()).normalize();
    let o = Point3::origin();
    let long = || whole_at(ball(o - z, 1.0, z), z, o, 100.0);
    let short = || whole_at(ball(o + tilted, 1.0, tilted), -tilted, o, 0.01);
    for (what, s) in [
        ("long first", vec![long(), short()]),
        ("short first", vec![short(), long()]),
    ] {
        assert_eq!(
            read(s),
            TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable)),
            "{what}"
        );
    }
}

/// **A spur's tip is the whole turn**: the loop leaving back along the
/// half-edge it came in by is four quarter turns, where two departures
/// along one direction are a cusp, refused. Red where a spur's tip reads as a cusp, or a
/// cusp as a whole turn.
#[test]
fn a_spurs_tip_is_the_whole_turn_and_a_cusp_refuses() {
    let z = v(0.0, 0.0, 1.0);
    let d = v(2.0, 0.0, 0.0);
    let tip = corner_fan(
        Point3::origin(),
        z,
        (Dir::row(d), Dir::row(d)),
        [Some(Vec3::zero()); 2],
        true,
        band(),
    )
    .expect("a spur's tip")
    .fan()
    .expect("a spur's tip");
    assert_eq!(tip.len(), 4, "{tip:?}");
    assert!(matches!(
        corner_fan(
            Point3::origin(),
            z,
            (Dir::row(d), Dir::row(d)),
            [Some(Vec3::zero()); 2],
            false,
            band()
        ),
        Err(TouchUnread::Curved(CurvedUnread::Unreadable))
    ));
}

/// **A bound in band of another sector's plane refuses in band**: a
/// corner on a ball's tangent plane, one of its edges off the plane by
/// three of the band's zero. Red where an in-band reading is passed as
/// off the plane.
#[test]
fn a_bound_in_band_of_another_plane_refuses_in_band() {
    let k = edges(3);
    let lift = 3.0 * band().zero();
    let ring = [v(1.0, 0.0, lift), v(-0.2, 0.3, 1.0), v(-0.1, -0.4, 1.0)];
    let mut s = corner(&ring, true, &k, &[]);
    s.push(whole(sphere(-1.0), true));
    assert_eq!(read(s), TouchVerdict::Unread(TouchUnread::InBand));
}

/// **A bound kept on another's bound is kept only ahead of it**: two
/// half-planes on curved carriers about one line, one bounded by the
/// line edge `A` along `+x` and the closed curved edge `D` along `−x`,
/// the other by `D` along `+x` and the line edge `C` along `−x` — `D`
/// one vertex's edge, leaving along one direction and coming back along
/// the other. `A` lies on the other's bound along `D`, another edge and
/// a curve, so it refuses; `C`'s line behind that bound is no bound `A`
/// lies on. Red where a bound is kept on a bound it lies behind.
#[test]
fn a_bound_is_kept_only_on_a_bound_it_lies_ahead_on() {
    let k = edges(3);
    let (a, c, d) = (k[0], k[1], k[2]);
    let x = v(1.0, 0.0, 0.0);
    let half = |n: Vec3<f64>, bounds| {
        let fan = TangentFan::Corner {
            d0: Dir::row(x),
            d1: Dir::row(-x),
            bounds,
            spur: false,
        };
        sector(
            cylinder(),
            geom_brep::FaceSense::ALONG,
            n,
            Point3::origin(),
            fan,
            band(),
        )
        .unwrap()
    };
    let s = vec![
        half(v(0.0, 0.0, 1.0), [tag(a, true), tag(d, false)]),
        half(v(0.0, -1.0, 0.0), [tag(d, false), tag(c, true)]),
    ];
    assert_eq!(
        read(s),
        TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable))
    );
}

/// **Only a spur's tip is the whole turn**: two departures a tenth of the
/// band's zero apart along one edge's two ends (a closed edge's one
/// vertex, not a spur) are a cusp, refused either way round. Red where a
/// near-full turn reads as the whole one.
#[test]
fn a_near_full_turn_off_one_edge_is_a_cusp() {
    let z = v(0.0, 0.0, 1.0);
    let d0 = v(2.0, 0.0, 0.0);
    let tiny = 0.1 * band().zero();
    for d1 in [v(2.0, tiny, 0.0), v(2.0, -tiny, 0.0)] {
        assert!(
            matches!(
                corner_fan(
                    Point3::origin(),
                    z,
                    (Dir::row(d0), Dir::row(d1)),
                    [Some(Vec3::zero()); 2],
                    false,
                    band()
                ),
                Err(TouchUnread::Curved(CurvedUnread::Unreadable))
            ),
            "{d1:?}"
        );
    }
}

/// A corner standing on the plane `z = 0` at the origin, one line edge
/// along `+x` in it, and `other`'s whole tangent plane there, outward
/// `+z`, its material below.
fn corner_on(other: geom::Surface<f64>, sense: geom_brep::FaceSense) -> TouchVerdict {
    let k = edges(3);
    let n = v(0.0, 0.0, 1.0);
    let frame = crate::census::carrier_frame(&other).unwrap();
    let fan = TangentFan::Inside {
        reach: ex(2.0),
        frame,
    };
    let whole = sector(other, sense, n, Point3::origin(), fan, band()).unwrap();
    let ring = [v(1.0, 0.0, 0.0), v(-0.2, 0.3, 1.0), v(-0.1, -0.4, 1.0)];
    let mut s = corner(&ring, true, &k, &[]);
    s.push(whole);
    read(s)
}

/// **A line edge in a huge sphere's or cylinder's tangent plane lies in
/// the face only along a cylinder's ruling**: radius 1e9, so the edge's
/// far end stands within the band of the carrier whichever way it runs.
/// Along the ruling it reads. On a sphere, which has no ruling, and
/// across a cylinder's ruling, it is read one order down, where the
/// carrier falls `l²/2R` under the edge at its unit arm: refused where
/// the band leaves that fall in band, and a rest where the band reads
/// it, never kept at first order. Red where the band alone keeps a line
/// on a carrier.
#[test]
fn a_line_in_a_huge_carriers_plane_is_kept_only_along_a_ruling() {
    let big = 1e9;
    let sphere = geom::Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, -big),
            v(0.0, 0.0, 1.0),
            v(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(big, geom_core::Tol::witness()),
    };
    let tube = |axis: Vec3<f64>| geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, -big), axis, v(0.0, 0.0, 1.0)),
        radius: geom::Radius::fixture(big, geom_core::Tol::witness()),
    };
    let refused = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    let fall = 0.5 / big;
    for (what, got) in [
        ("a sphere", corner_on(sphere, geom_brep::FaceSense::ALONG)),
        (
            "across a ruling",
            corner_on(tube(v(0.0, 1.0, 0.0)), geom_brep::FaceSense::ALONG),
        ),
    ] {
        if fall < band().zero() {
            assert_eq!(got, refused, "{what}");
        } else if fall > 2.0 * band().escalate() {
            assert!(matches!(got, TouchVerdict::Rest(_)), "{what}: {got:?}");
        } else {
            assert!(
                got == refused || matches!(got, TouchVerdict::Rest(_)),
                "{what}: {got:?}"
            );
        }
    }
    assert!(
        matches!(
            corner_on(tube(v(1.0, 0.0, 0.0)), geom_brep::FaceSense::ALONG),
            TouchVerdict::Rest(_)
        ),
        "along a ruling"
    );
}

/// **A frame direction opposite the normal turns no fan**: a sphere's
/// whole plane on its equator opposite its reference direction, outward
/// `−u_ref`, so the first frame direction is the normal reversed. The
/// fan turns from another of the frame, in the plane; two balls kissing
/// there refuse. Red where a direction is taken as square to the normal
/// for lying below `+0.6` only.
#[test]
fn a_frame_direction_opposite_the_normal_turns_no_fan() {
    let a = v(0.2, -0.5, 0.8).normalize();
    let u = a.cross(v(0.3, -0.7, 0.2)).normalize();
    let p = Point3::new(0.3, -0.2, 0.1);
    let r = 0.7;
    let frame = crate::census::carrier_frame(&ball(p + u * r, r, a)).unwrap();
    let along = in_plane(p, -u, frame, band()).unwrap();
    assert!(
        along.dot(u).abs() < 1e-14 && (along.norm() - 1.0).abs() < 1e-14,
        "{along:?}"
    );
    let s = vec![
        whole_at(ball(p + u * r, r, a), -u, p, 1.0),
        whole_at(ball(p - u * r, r, a), u, p, 1.0),
    ];
    assert_eq!(
        read_at(p, s),
        TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable))
    );
}

/// **A direction known within an error decides nothing that the error could
/// change** ([`Dir::error_over`]). A corner stands with its apex on a floor, one
/// of its edges leaving at a small angle to the floor; the link is given
/// that edge off its true angle by its error, either way. An edge above
/// the floor is a touch and is never called a crossing, and one below it
/// is a crossing and never rests. An error of a tenth of the band leaves a
/// clear angle read.
///
/// Red where a sign, or a Zero, is taken without the error.
fn a_reading_the_error_could_change_is_undecided<T: Decide>() {
    let (k, eps) = (edges(3), Tol::witness().eps());
    let read_off = |angle: f64, error: Option<f64>| {
        let ray = v(angle.cos(), 0.0, angle.sin());
        let ring = [ray, v(-0.2, 0.3, 1.0), v(-0.1, -0.4, 1.0)];
        let at = |w: Vec3<f64>| Vec3::new(T::from_f64(w.x), T::from_f64(w.y), T::from_f64(w.z));
        let axis = ring[0] + ring[1] + ring[2];
        let face = |i: usize| {
            let (a, b) = (i, (i + 1) % 3);
            let m = ring[a].cross(ring[b]).normalize();
            let (m, a, b) = if m.dot(axis) < 0.0 {
                (m, a, b)
            } else {
                (-m, b, a)
            };
            let bound = |i: usize| {
                let dir = Dir::row(at(ring[i]));
                let dir = if i == 0 {
                    dir.row_astray(at(m), error.map(T::from_f64))
                } else {
                    dir
                };
                let bound = Bound {
                    edge: k[i],
                    line: i != 0,
                    circle: false,
                    bend: Some(Vec3::zero()),
                };
                (dir, bound)
            };
            let ((d0, b0), (d1, b1)) = (bound(a), bound(b));
            let fan = TangentFan::Corner {
                d0,
                d1,
                bounds: [b0, b1],
                spur: false,
            };
            (m, fan)
        };
        let floor = TangentFan::Inside {
            reach: geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(
                T::from_f64(2.0),
            )),
            frame: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)].map(at),
        };
        let faces = [face(0), face(1), face(2), (v(0.0, 0.0, 1.0), floor)];
        let sectors = faces.map(|(m, fan)| {
            let side = m.cross(v(0.3, 0.8, 0.1)).normalize();
            let surface = geom::Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), at(m), at(side)),
            };
            let along = geom_brep::FaceSense::ALONG;
            sector(surface, along, at(m), Point3::origin(), fan, band())
        });
        match sectors.into_iter().collect::<Result<Vec<_>, _>>() {
            Ok(sectors) => rest::one_material_tangent(
                &Link::of(Point3::origin(), sectors).expect("a link"),
                band(),
            ),
            Err(why) => TouchVerdict::Unread(why),
        }
    };
    let mut undecided = 0;
    for error in [0.1 * eps, 0.9 * eps, 3.0 * eps, 40.0 * eps, 4.4e-6] {
        for angle in [0.3, 1.2, 4.0, 9.0, 11.0, 30.0, 1e3, 1e5].map(|a: f64| a * eps) {
            for (below, given) in [
                (false, angle - error),
                (false, angle + error),
                (true, -angle - error),
                (true, -angle + error),
            ] {
                let got = read_off(given, Some(error));
                match got {
                    TouchVerdict::Crossing => assert!(
                        below,
                        "a touch {angle:e} above, given {given:e} within {error:e}, crosses"
                    ),
                    // An edge below by no more than the band is a touch as
                    // the band reads one.
                    TouchVerdict::Rest(_) => assert!(
                        !below || angle <= eps,
                        "a crossing {angle:e} deep, given {given:e} within {error:e}, rests"
                    ),
                    TouchVerdict::Unread(_) => {
                        undecided += 1;
                        assert!(
                            error > 0.2 * eps || angle < 30.0 * eps,
                            "{angle:e}, given {given:e} within {error:e}: {got:?}"
                        );
                    }
                }
            }
        }
    }
    assert!(undecided > 0, "no error reached the band");
    // Taken as exact, the same directions call a touch a crossing and rest
    // a crossing.
    assert_eq!(
        read_off(1e3 * eps - 4e3 * eps, None),
        TouchVerdict::Crossing
    );
    assert!(matches!(
        read_off(-1e3 * eps + 4e3 * eps, None),
        TouchVerdict::Rest(_)
    ));
}

#[test]
fn a_reading_the_error_could_change_is_undecided_f64() {
    a_reading_the_error_could_change_is_undecided::<f64>();
}

#[test]
fn a_reading_the_error_could_change_is_undecided_interval() {
    a_reading_the_error_could_change_is_undecided::<geom_core::Interval>();
}

/// **Two sheets that share an edge and cross never rest, however well the
/// edge is known.** Two faces past half a turn leave one edge along `x` in
/// two square planes, so both run on through `−x`, where they cross; a
/// third closes the corner. With the shared edge known exactly, or well
/// within the band, the link is a crossing. With an error past the band it
/// is one still where the two rays are named as one edge's, and undecided
/// where they are not.
///
/// Red where a shared edge excuses the two faces along it.
#[test]
fn two_sheets_that_share_an_edge_and_cross_never_rest() {
    let (k, eps) = (edges(3), Tol::witness().eps());
    let (x, y, z) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
    let read_with = |error: Option<f64>, named: bool| {
        let name = |ray: Dir<f64>, i: usize| {
            let (edge, way) = (k[i], Way::Out);
            if named {
                ray.on_edge(EdgeWay { edge, way })
            } else {
                ray
            }
        };
        let common = |m: Vec3<f64>| name(Dir::row(x).row_astray(m, error), 0);
        let (c, d) = (name(Dir::row(-y), 1), name(Dir::row(-z), 2));
        let face = |m: Vec3<f64>, (d0, i): (Dir<f64>, usize), (d1, j): (Dir<f64>, usize)| {
            let fan = TangentFan::Corner {
                d0,
                d1,
                bounds: [tag(k[i], false), tag(k[j], false)],
                spur: false,
            };
            let along = geom_brep::FaceSense::ALONG;
            sector(plane(m), along, m, Point3::origin(), fan, band())
        };
        let sectors = [
            face(z, (common(z), 0), (c, 1)),
            face(y, (d, 2), (common(y), 0)),
            face(x, (c, 1), (d, 2)),
        ];
        match sectors.into_iter().collect::<Result<Vec<_>, _>>() {
            Ok(sectors) => read(sectors),
            Err(why) => TouchVerdict::Unread(why),
        }
    };
    for named in [false, true] {
        assert_eq!(read_with(None, named), TouchVerdict::Crossing, "known");
        let well = read_with(Some(0.1 * eps), named);
        assert_eq!(well, TouchVerdict::Crossing, "a tenth of the band");
    }
    for error in [3.0 * eps, 1e3 * eps, 4.4e-6] {
        let got = read_with(Some(error), false);
        assert!(matches!(got, TouchVerdict::Unread(_)), "{error:e}: {got:?}");
        let got = read_with(Some(error), true);
        assert_eq!(got, TouchVerdict::Crossing, "{error:e}, as their edge");
    }
}

/// **No reading one order down takes a spline edge** (`second_order`): a
/// corner's edge along a ball's tangent plane parts from the ball by its
/// bend, and a cusp's two edges by theirs. Each reads where the edge is
/// known exactly; known within a hundredth of the band, it is a spline's,
/// whose bend is no evidence, and nothing is read.
#[test]
fn no_reading_one_order_down_takes_a_spline_edge() {
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let small = Some(0.01 * Tol::witness().eps());
    let x = v(1.0, 0.0, 0.0);
    let ring = [x, v(-0.2, 0.3, 1.0), v(-0.1, -0.4, 1.0)];
    let on_ball = |error: Option<f64>| {
        let mut s = corner(&ring, true, &edges(3), &[0]);
        for sector in s.iter_mut().map(|f| &mut f.sector) {
            for (a, b) in &mut sector.wedges {
                for d in [a, b] {
                    if (d.unit().get() - x).norm() < 1e-14 {
                        *d = d.row_astray(sector.outward, error);
                    }
                }
            }
        }
        s.push(whole(sphere(-1.0), true));
        read(s)
    };
    assert!(matches!(on_ball(None), TouchVerdict::Rest(_)));
    assert_eq!(on_ball(small), TouchVerdict::Unread(unread));
    let cusp = |error: Option<f64>| {
        let (d0, d1) = (Dir::row(x), Dir::row(x).row_astray(v(0.0, 0.0, 1.0), error));
        let bends = [Vec3::zero(), v(0.0, 1.0, 0.0)].map(Some);
        let z = v(0.0, 0.0, 1.0);
        corner_fan(Point3::origin(), z, (d0, d1), bends, false, band()).map(|t| t.fan().is_some())
    };
    assert_eq!(cusp(None), Ok(false), "a horn");
    assert_eq!(cusp(small), Err(unread), "a spline's cusp");
}

/// **Where a face held inside two edges ends is read with their directions'
/// errors** ([`ends_at_other`]): a second edge that leaves a little to one
/// side of the first, by less than the error it is known within, is no
/// answer either way, and by much more is the same answer as exactly
/// known. Two edges on one ray are read by their bends, which a spline has
/// none of. Red where the reading takes either direction as exact.
#[test]
fn where_a_face_ends_at_another_edge_is_read_with_the_errors() {
    let eps = Tol::witness().eps();
    let z = v(0.0, 0.0, 1.0);
    let read = |angle: f64, error: Option<f64>, either: bool| {
        let out = Dir::row(v(1.0, 0.0, 0.0));
        let back = Dir::row(v(angle.cos(), angle.sin(), 0.0));
        let (out, back) = if either {
            (out.row_astray(z, error), back)
        } else {
            (out, back.row_astray(z, error))
        };
        let bends = [Vec3::zero(), v(0.0, 1.0, 0.0)].map(Some);
        ends_at_other(
            Point3::origin(),
            z,
            (out, bends[0]),
            (back, bends[1]),
            band(),
        )
    };
    for either in [true, false] {
        for side in [1.0, -1.0] {
            let near = side * 100.0 * eps;
            assert_eq!(read(near, None, either), Ok(side > 0.0), "known exactly");
            assert_eq!(read(near, Some(eps), either), Ok(side > 0.0), "known well");
            let got = read(near, Some(300.0 * eps), either);
            assert_eq!(
                got,
                Err(TouchUnread::InBand),
                "side {side}, within its error"
            );
        }
        assert_eq!(read(0.0, None, either), Ok(true), "a horn");
        assert_eq!(
            read(0.0, Some(0.01 * eps), either),
            Err(TouchUnread::Curved(CurvedUnread::Unreadable)),
            "a spline on the other's ray"
        );
    }
}
