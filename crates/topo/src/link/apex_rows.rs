//! **A cone's apex read as its nappes, and two arcs of one circle kept**
//! ([`rest::one_material`]): a cone face's corner at its apex
//! ([`ApexLobe`]) against whole planes and half-planes through it and
//! against a second nappe, and a
//! boss resting on its own plate's hole, the two rims one circle through
//! the point. Each row near the origin and a kilometre off it, in `f64`
//! and in `Interval`, its directions in the frames [`v`] and [`w`] name.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom_core::{Interval, Tol};

use super::*;
use crate::offset_nappe::Nappe;

/// A tangent plane's reach stated exactly, for a row.
fn ex<T: Decide>(l: f64) -> geom_brep::LeverBounds<T> {
    geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::from_f64(l)))
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance is a band")
}

/// `(x, y, z)` in the rows' frame, the world's own: the planes the
/// nappe rests on, square to `y`, then span the apex's `x` and `z`. One
/// spanning its `x` and `y` (a kilometre and two off) reads its own rays
/// against its own wedges in band on `Interval` at the finest band (as
/// `lens_rows::v` finds).
fn v<T: Real>(x: f64, y: f64, z: f64) -> Vec3<T> {
    Vec3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z))
}

/// The direction along `(x, y, z)`, lifted into `T` as
/// a direction (`UnitVec3`'s walk).
fn unit<T: Real>(x: f64, y: f64, z: f64) -> geom_core::UnitVec3<T> {
    geom_core::UnitVec3::along(Vec3::new(x, y, z)).fixture_at(T::from_f64)
}

/// `(x, y, z)` turned a third of a turn about `(1, 1, 1)` to `(z, x, y)`,
/// as `lens_rows::v` turns its own: the boss's floor and the plate's top,
/// square to `z` here, then span the apex's `y` and `z`.
fn w<T: Real>(x: f64, y: f64, z: f64) -> Vec3<T> {
    Vec3::new(T::from_f64(z), T::from_f64(x), T::from_f64(y))
}

/// Where the rows stand: the origin, and a kilometre off it.
fn apexes<T: Real>() -> [Point3<T>; 2] {
    [
        Point3::origin(),
        Point3::new(
            T::from_f64(1000.0),
            T::from_f64(-2000.0),
            T::from_f64(500.0),
        ),
    ]
}

/// `n` distinct edge keys.
fn edges(n: usize) -> Vec<EdgeKey> {
    let mut keys = slotmap::SlotMap::<EdgeKey, ()>::with_key();
    (0..n).map(|_| keys.insert(())).collect()
}

/// `n` distinct surface keys.
fn carriers(n: usize) -> Vec<crate::SurfaceKey> {
    let mut keys = slotmap::SlotMap::<crate::SurfaceKey, ()>::with_key();
    (0..n).map(|_| keys.insert(())).collect()
}

/// The half-angle of the rows' cones: 30°.
const ALPHA: f64 = core::f64::consts::FRAC_PI_6;

/// The cone of half-angle [`ALPHA`] at `p`, its nappe along `−y`, of
/// `Face::sense` `sense` (its material inside where set).
fn cone<T: Real>(p: Point3<T>, sense: geom_brep::FaceSense) -> crate::sector_face::ConeApex<T> {
    crate::sector_face::ConeApex::stated(
        p,
        geom_core::UnitVec3::exact_y(),
        T::from_f64(ALPHA),
        v(1.0, 0.0, 0.0),
        sense,
    )
}

/// The nappe's unit ruling at azimuth `phi` about `−y`, from `+x`.
fn ruling<T: Real>(phi: f64) -> Vec3<T> {
    let (s, c) = ALPHA.sin_cos();
    v(s * phi.cos(), -c, s * phi.sin())
}

/// The nappe whole, as one face's corner leaving its apex and coming
/// back along one edge (a spur).
fn spur<T: Decide>(p: Point3<T>, sense: geom_brep::FaceSense) -> TangentPiece<T> {
    let (e, k) = (edges(1)[0], carriers(1)[0]);
    TangentPiece::Apex(ApexLobe::of_rulings(
        (cone(p, sense), Nappe::Mirror),
        k,
        p,
        [(Dir::row(ruling(0.0)), e), (Dir::row(ruling(0.0)), e)],
        true,
    ))
}

/// The nappe as two faces' corners, from the ruling at azimuth `0` round
/// to `turn` and back, each bounded by the other's two edges; on the
/// carriers `on`, of senses `senses`.
fn halves<T: Decide>(
    p: Point3<T>,
    turn: f64,
    on: [crate::SurfaceKey; 2],
    senses: [bool; 2],
) -> [TangentPiece<T>; 2] {
    let e = edges(2);
    let (a, b) = (ruling::<T>(0.0), ruling::<T>(turn));
    [
        TangentPiece::Apex(ApexLobe::of_rulings(
            (
                cone(p, geom_brep::FaceSense::of_same_sense(senses[0])),
                Nappe::Mirror,
            ),
            on[0],
            p,
            [(Dir::row(a), e[0]), (Dir::row(b), e[1])],
            false,
        )),
        TangentPiece::Apex(ApexLobe::of_rulings(
            (
                cone(p, geom_brep::FaceSense::of_same_sense(senses[1])),
                Nappe::Mirror,
            ),
            on[1],
            p,
            [(Dir::row(b), e[1]), (Dir::row(a), e[0])],
            false,
        )),
    ]
}

/// A whole plane through `p` of outward unit `m`, its material behind it.
fn whole<T: Decide>(p: Point3<T>, m: Vec3<T>) -> TangentPiece<T> {
    let surface = geom::Surface::Plane {
        frame: geom::Frame::new(p, m, m.cross(v::<T>(1.0, 0.3, 0.7)).normalize()),
    };
    let fan = TangentFan::Inside {
        reach: ex(2.0),
        frame: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
    };
    FaceSector::tangent(surface, geom_brep::FaceSense::ALONG, m, p, fan, band())
        .expect("a whole plane")
}

/// The needle's cone with its nappe's axis turned `gamma` off `−y`
/// toward `+x`, its apex `off` from `p`: under the plane `y = 0` its
/// nearest ruling stands `cos(α + γ)` below a unit out.
fn tipped_cone<T: Real>(p: Point3<T>, gamma: f64, off: Vec3<T>) -> crate::sector_face::ConeApex<T> {
    crate::sector_face::ConeApex::stated(
        p + off,
        unit(gamma.sin(), -gamma.cos(), 0.0),
        T::from_f64(ALPHA),
        v(0.0, 0.0, 1.0),
        geom_brep::FaceSense::AGAINST,
    )
}

/// The tipped cone's unit ruling square to its tip toward `±z` (`side`).
fn tipped_ruling<T: Real>(gamma: f64, side: f64) -> Vec3<T> {
    let (s, c) = ALPHA.sin_cos();
    v(c * gamma.sin(), -c * gamma.cos(), side * s)
}

/// [`tipped_cone`] whole, as one spur corner along its ruling toward `+z`
/// scaled to `reach`, the corner's vertex at `p`.
fn tipped_by<T: Decide>(p: Point3<T>, gamma: f64, reach: f64, off: Vec3<T>) -> TangentPiece<T> {
    let (e, k) = (edges(1)[0], carriers(1)[0]);
    let along = tipped_ruling::<T>(gamma, 1.0) * T::from_f64(reach);
    TangentPiece::Apex(ApexLobe::of_rulings(
        (tipped_cone(p, gamma, off), Nappe::Opening),
        k,
        p,
        [(Dir::row(along), e), (Dir::row(along), e)],
        true,
    ))
}

/// [`tipped_by`] a unit out, its apex at `p`.
fn tipped<T: Decide>(p: Point3<T>, gamma: f64) -> TangentPiece<T> {
    tipped_by(p, gamma, 1.0, Vec3::zero())
}

fn read<T: Decide>(p: Point3<T>, pieces: Vec<TangentPiece<T>>) -> TouchVerdict {
    rest::one_material_tangent(&Link::of_tangent(p, pieces).expect("a link"), band())
}

/// **A spline's slope at the apex does not say which half the face lies
/// on.** A whole nappe whose seam leaves toward the other half, or halves of
/// one with such a seam between them, on a whole plane. The seam of a spline
/// is not asked: the void under the plane's own material is a needle and
/// rests, and the solid there crosses, as with the seam along its ruling. Two
/// corners between a spline and a line are not told apart, and make no nappe.
/// An edge that is a ruling of the other half is no edge of this nappe. Red
/// where the half or the nappe's ruling is read off the seam.
fn a_splines_slope_at_the_apex_does_not_say_which_half<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::NoTangentPlane));
    let up = v::<T>(0.0, 1.0, 0.0);
    for p in apexes::<T>() {
        // The nappe is along `−y`; the seam leaves above the plane or in it.
        for lean in [0.2, 1e-3, 0.0, -1e-3] {
            let seam = Dir::row(v::<T>(1.0, lean, 0.0).normalize());
            let nappe = |sense, along: bool| {
                TangentPiece::Apex(ApexLobe {
                    cone: cone(p, sense),
                    carrier: carriers(1)[0],
                    vertex: p,
                    nappe: Nappe::Mirror,
                    ends: [(seam, edges(1)[0]); 2],
                    along: [along; 2],
                    spur: true,
                })
            };
            let got = read(
                p,
                vec![nappe(geom_brep::FaceSense::AGAINST, false), whole(p, up)],
            );
            assert!(
                matches!(got, TouchVerdict::Rest(_)),
                "a needle, its seam {lean} off, at {p:?}: {got:?}"
            );
            assert_eq!(
                read(
                    p,
                    vec![nappe(geom_brep::FaceSense::ALONG, false), whole(p, up)]
                ),
                TouchVerdict::Crossing,
                "a thorn in the material, its seam {lean} off, at {p:?}"
            );
            if lean == 0.2 {
                assert_eq!(
                    read(
                        p,
                        vec![nappe(geom_brep::FaceSense::AGAINST, true), whole(p, up)]
                    ),
                    unread,
                    "a ruling of the other half at {p:?}"
                );
            }
        }
        let two = |along: [bool; 2], other: Nappe| {
            let k = carriers(1)[0];
            let mut two = halves(p, core::f64::consts::PI, [k, k], [false; 2])
                .into_iter()
                .collect::<Vec<_>>();
            for (piece, along) in two.iter_mut().zip([along, [along[1], along[0]]]) {
                let TangentPiece::Apex(lobe) = piece else {
                    panic!("a half is a lobe")
                };
                lobe.along = along;
            }
            if let TangentPiece::Apex(lobe) = &mut two[1] {
                lobe.nappe = other;
            }
            two.push(whole(p, up));
            read(p, two)
        };
        let got = two([true; 2], Nappe::Mirror);
        assert!(matches!(got, TouchVerdict::Rest(_)), "two halves: {got:?}");
        for along in [[false, true], [true, false], [false; 2]] {
            assert_eq!(two(along, Nappe::Mirror), unread, "{along:?} at {p:?}");
        }
        assert_eq!(two([true; 2], Nappe::Opening), unread, "one half on each");
    }
}

/// **A nappe off every plane is the thorn or the needle it bounds.** A
/// cone's apex on a whole plane, the nappe under it: a void cone in the
/// plane's material (a needle, the tipped cone's `h ∖ c`), and a solid
/// cone under the plane's material above (a thorn, `c ∪ h`), rest, as
/// they do with the plane tilted while it holds the nappe off, and with
/// the nappe as two faces' halves on one carrier. A solid cone inside
/// the material, or a void one outside it, winds a third value beside the
/// plane's two: a crossing. A thorn alone rests; a needle alone, with
/// no material round it to read, is not read, nor is a nappe not held
/// whole (one half alone, two halves on two carriers or of two senses, or
/// two whole turns). Red where the region
/// round the nappe is not read, its material is read the other way
/// round, a nappe on the wrong side of the material passes, or a nappe
/// not held whole is read.
fn a_nappe_off_every_plane_is_the_thorn_or_needle_it_bounds<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::NoTangentPlane));
    let up = v::<T>(0.0, 1.0, 0.0);
    for p in apexes::<T>() {
        let rests = |what: &str, pieces: Vec<TangentPiece<T>>| {
            let got = read(p, pieces);
            assert!(
                matches!(got, TouchVerdict::Rest(_)),
                "{what} at {p:?}: {got:?}"
            );
        };
        rests(
            "a needle under its plane",
            vec![spur(p, geom_brep::FaceSense::AGAINST), whole(p, up)],
        );
        rests(
            "a thorn under the plane's material",
            vec![spur(p, geom_brep::FaceSense::ALONG), whole(p, -up)],
        );
        rests(
            "a needle under a tilted plane",
            vec![
                spur(p, geom_brep::FaceSense::AGAINST),
                whole(p, (v::<T>(0.2, 1.0, 0.1)).normalize()),
            ],
        );
        let k = carriers(2);
        let mut two = halves(p, core::f64::consts::PI, [k[0], k[0]], [false; 2])
            .into_iter()
            .collect::<Vec<_>>();
        two.push(whole(p, up));
        rests("a needle in two halves", two);
        assert_eq!(
            read(p, vec![spur(p, geom_brep::FaceSense::ALONG), whole(p, up)]),
            TouchVerdict::Crossing,
            "a thorn inside the material at {p:?}"
        );
        assert_eq!(
            read(
                p,
                vec![spur(p, geom_brep::FaceSense::AGAINST), whole(p, -up)]
            ),
            TouchVerdict::Crossing,
            "a needle outside the material at {p:?}"
        );
        rests("a thorn alone", vec![spur(p, geom_brep::FaceSense::ALONG)]);
        assert_eq!(
            read(p, vec![spur(p, geom_brep::FaceSense::AGAINST)]),
            unread,
            "a needle alone, no material round it, at {p:?}"
        );
        let [a, _] = halves(p, core::f64::consts::PI, [k[0], k[0]], [false; 2]);
        assert_eq!(
            read(p, vec![a, whole(p, up)]),
            unread,
            "a half alone at {p:?}"
        );
        for (what, on, senses) in [
            ("two carriers", [k[0], k[1]], [false; 2]),
            ("two senses", [k[0], k[0]], [false, true]),
        ] {
            let mut two = halves(p, core::f64::consts::PI, on, senses)
                .into_iter()
                .collect::<Vec<_>>();
            two.push(whole(p, up));
            assert_eq!(read(p, two), unread, "{what} at {p:?}");
        }
        // One half twice over, along four edges: no nappe whole.
        let e = edges(4);
        let (a, b) = (ruling::<T>(0.0), ruling::<T>(core::f64::consts::PI));
        let lobe = |ends: [(Vec3<T>, EdgeKey); 2]| {
            TangentPiece::Apex(ApexLobe::of_rulings(
                (cone(p, geom_brep::FaceSense::AGAINST), Nappe::Mirror),
                k[0],
                p,
                ends.map(|(d, e)| (Dir::row(d), e)),
                false,
            ))
        };
        let doubled = vec![
            lobe([(a, e[0]), (b, e[1])]),
            lobe([(a, e[2]), (b, e[3])]),
            whole(p, up),
        ];
        assert_eq!(read(p, doubled), unread, "one half twice at {p:?}");
        let mut twice = halves(p, 0.0, [k[0], k[0]], [false; 2])
            .into_iter()
            .collect::<Vec<_>>();
        twice.push(whole(p, up));
        // Two rulings on one ray read apart Zero, a kilometre off too:
        // the reading is two unit directions' distance apart at the arm,
        // with no point a kilometre off to round.
        assert_eq!(
            read(p, twice),
            TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::NoTangentPlane)),
            "two whole turns at {p:?}"
        );
    }
}

/// **A plane the nappe does not keep off crosses it or refuses.** A whole
/// plane holding the cone's axis crosses the nappe; one tangent to it
/// along a ruling, or with the cone tipped so its nearest ruling stands
/// in band of the plane at the arm, refuses in band, and the same tip
/// past the escalation rests. A half-plane whose plane cuts the nappe but whose sector stands
/// above it is not read. Red where a plane's side is read uncharged by
/// the rulings' spread, a decided straddle is taken for either side, or a
/// half-plane is taken for its whole plane.
fn a_plane_the_nappe_does_not_keep_off_crosses_it_or_refuses<T: Decide>() {
    let e = band().escalate();
    for p in apexes::<T>() {
        assert_eq!(
            read(
                p,
                vec![
                    spur(p, geom_brep::FaceSense::AGAINST),
                    whole(p, v(1.0, 0.0, 0.0))
                ]
            ),
            TouchVerdict::Crossing,
            "a plane through the axis at {p:?}"
        );
        let up = v::<T>(0.0, 1.0, 0.0);
        let gamma = core::f64::consts::FRAC_PI_2 - ALPHA;
        assert_eq!(
            read(p, vec![tipped(p, gamma), whole(p, up)]),
            TouchVerdict::Unread(TouchUnread::InBand),
            "a plane tangent along a ruling at {p:?}"
        );
        // The nearest ruling `sin δ` under the plane a unit out.
        for (frac, rests) in [(0.5, false), (2.0, true)] {
            let delta = (frac * e).asin();
            let got = read(p, vec![tipped(p, gamma - delta), whole(p, up)]);
            if rests {
                assert!(
                    matches!(got, TouchVerdict::Rest(_)),
                    "the nearest ruling {frac} of the escalation under at {p:?}: {got:?}"
                );
            } else {
                assert_eq!(
                    got,
                    TouchVerdict::Unread(TouchUnread::InBand),
                    "the nearest ruling {frac} of the escalation under at {p:?}"
                );
            }
        }
        // An edge along `x`, its two faces the half of `z = 0` above the
        // nappe and the half of `y = 0` toward `+z`: the first one's plane
        // holds the axis, but its sector stands clear of the nappe.
        let k = edges(1)[0];
        let half = |m: Vec3<T>, along: Vec3<T>| {
            let surface = geom::Surface::Plane {
                frame: geom::Frame::new(p, m, along),
            };
            let fan = TangentFan::Edge {
                along: UnitVec3::along(along),
                reach: ex(2.0),
                edge: Bound {
                    edge: k,
                    line: true,
                    circle: false,
                    bend: Vec3::zero(),
                    most: Vec3::zero().norm(),
                    runs: None,
                },
                ends: None,
            };
            FaceSector::tangent(surface, geom_brep::FaceSense::ALONG, m, p, fan, band())
                .expect("a half-plane")
        };
        let book = vec![
            spur(p, geom_brep::FaceSense::AGAINST),
            half(v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            half(v(0.0, 1.0, 0.0), v(-1.0, 0.0, 0.0)),
        ];
        assert_eq!(
            read(p, book),
            TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::NoTangentPlane)),
            "a half-plane over the nappe at {p:?}"
        );
    }
}

/// The boss resting on its own plate's hole about `p`, both rims of
/// radius `0.3` about the boss's axis `0.3` behind `p` along `x`, its
/// hole's rim bending by `hole` (its curvature vector along `x`) and
/// held a circle's where `circle`: the boss's wall over `z = 0` (two
/// corners at its seam along `+z`), its floor, the plate's top, and the
/// hole's wall under it.
fn boss_on_hole<T: Decide>(p: Point3<T>, hole: f64, circle: bool) -> Vec<TangentPiece<T>> {
    let k = edges(4);
    let (seam, rim_out, rim_in, rim) = (k[0], k[1], k[2], k[3]);
    let r = 0.3;
    let wall = geom::Surface::Cylinder {
        frame: geom::Frame::new(p - w::<T>(r, 0.0, 0.0), w(0.0, 0.0, 1.0), w(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture_at(r, geom_core::Tol::witness()),
    };
    let bore = geom::Surface::Cylinder {
        frame: geom::Frame::new(p - w::<T>(r, 0.0, 0.5), w(0.0, 0.0, -1.0), w(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture_at(r, geom_core::Tol::witness()),
    };
    let arc = |edge, bend: f64, circle| Bound {
        edge,
        line: false,
        circle,
        bend: w(bend, 0.0, 0.0),
        most: w(bend, 0.0, 0.0).norm(),
        runs: None,
    };
    let boss = arc(rim_out, -1.0 / r, true);
    let boss_in = arc(rim_in, -1.0 / r, true);
    let lip = arc(rim, hole, circle);
    let line = Bound {
        edge: seam,
        line: true,
        circle: false,
        bend: Vec3::zero(),
        most: Vec3::zero().norm(),
        runs: None,
    };
    let s = T::from_f64(0.2);
    let corner = |surface: geom::Surface<T>, m: Vec3<T>, (d0, d1): (Vec3<T>, Vec3<T>), bounds| {
        let fan = TangentFan::Corner {
            d0: Dir::row(d0 * s),
            d1: Dir::row(d1 * s),
            bounds,
            spur: false,
        };
        FaceSector::tangent(surface, geom_brep::FaceSense::ALONG, m, p, fan, band())
            .expect("a corner")
    };
    let along = |surface: geom::Surface<T>, sense, m: Vec3<T>, a: Vec3<T>| {
        let fan = TangentFan::Edge {
            along: UnitVec3::along(a),
            reach: ex(0.2),
            edge: lip,
            ends: None,
        };
        FaceSector::tangent(surface, sense, m, p, fan, band()).expect("a half-plane")
    };
    let plane = |m: Vec3<T>| geom::Surface::Plane {
        frame: geom::Frame::new(p, m, w(1.0, 0.0, 0.0)),
    };
    let x = w::<T>(1.0, 0.0, 0.0);
    let (y, z) = (w::<T>(0.0, 1.0, 0.0), w::<T>(0.0, 0.0, 1.0));
    vec![
        corner(wall.clone(), x, (z, -y), [line, boss]),
        corner(wall, x, (y, z), [boss_in, line]),
        corner(plane(-z), -z, (-y, y), [boss, boss_in]),
        along(plane(z), geom_brep::FaceSense::ALONG, z, -y),
        along(bore, geom_brep::FaceSense::AGAINST, -x, y),
    ]
}

/// **Two arcs of one circle are kept as one.** A boss resting on its own
/// plate's hole, the two rims one circle through the point (the boss's
/// vertex inside the shared arc), touches along the rim with its
/// material and the plate's in opposite quarters: a rest. The same rims
/// held as arcs of no circle are not read, the hole's rim bending in band
/// of the boss's refuses in band, and the hole's rim bending tighter, which
/// puts the boss's floor on the plate's top over a crescent. Red where
/// two arcs are kept by their bends alone, or two bends that differ are
/// kept.
fn two_arcs_of_one_circle_are_kept_as_one<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    let e = band().escalate();
    let boss = -1.0 / 0.3;
    for p in apexes::<T>() {
        let got = read(p, boss_on_hole(p, boss, true));
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "the rims one circle at {p:?}: {got:?}"
        );
        assert_eq!(
            read(p, boss_on_hole(p, boss, false)),
            unread,
            "the hole's rim no circle at {p:?}"
        );
        // A bend `2·frac·e/l²` off the boss's, at the arm `l = 0.2`.
        let off = 2.0 * 0.5 * e / 0.04;
        assert_eq!(
            read(p, boss_on_hole(p, boss - off, true)),
            TouchVerdict::Unread(TouchUnread::InBand),
            "the hole's rim bending in band of the boss's at {p:?}"
        );
        assert_eq!(
            read(p, boss_on_hole(p, -1.0 / 0.2, true)),
            unread,
            "the hole's rim tighter at {p:?}"
        );
    }
}

/// A planar face's corner at `p` of outward unit `m` along one ray
/// `d`, from the edge `ends[0]` round to `ends[1]`: a horn, where the two
/// bend apart.
fn horn<T: Decide>(p: Point3<T>, m: Vec3<T>, d: Vec3<T>, ends: [Bound<T>; 2]) -> TangentPiece<T> {
    let surface = geom::Surface::Plane {
        frame: geom::Frame::new(p, m, m.cross(v::<T>(1.0, 0.3, 0.7)).normalize()),
    };
    let fan = TangentFan::Corner {
        d0: Dir::row(d),
        d1: Dir::row(d),
        bounds: ends,
        spur: false,
    };
    let piece = FaceSector::tangent(surface, geom_brep::FaceSense::ALONG, m, p, fan, band())
        .expect("a corner's piece");
    assert!(matches!(piece, TangentPiece::Horn(_)), "a horn");
    piece
}

/// The three horns of a needle of void along `+x` from `p`, one order
/// down the triangle of a line edge at `0` and two arcs bending toward
/// `y` and `z`: `second_order_rows`' thorn, every normal and loop turned
/// round.
fn needle<T: Decide>(p: Point3<T>, keys: [EdgeKey; 3]) -> Vec<TangentPiece<T>> {
    let d = v::<T>(2.0, 0.0, 0.0);
    let bound = |edge, bend: Vec3<T>, line| Bound {
        edge,
        line,
        circle: false,
        bend,
        most: bend.norm(),
        runs: None,
    };
    let l = bound(keys[0], Vec3::zero(), true);
    let a = bound(keys[1], v(0.0, 1.0, 0.0), false);
    let b = bound(keys[2], v(0.0, 0.0, 1.0), false);
    let s = core::f64::consts::FRAC_1_SQRT_2;
    vec![
        horn(p, v(0.0, 0.0, 1.0), d, [l, a]),
        horn(p, v(0.0, 1.0, 0.0), d, [b, l]),
        horn(p, v(0.0, -s, -s), d, [a, b]),
    ]
}

/// **A nappe is read only beside a rest of one material and no horn.**
/// Two whole planes crossing, each holding the nappe off, cross; a thorn
/// in the material of a plane and a ball's tangent plane on it refuses as
/// that rest does, though its axis reads inside it. A needle
/// of void along one of the nappe's rulings, in the plane's material with
/// the nappe, rests without the nappe and is not read beside it: its
/// sheets straddle the nappe one order down. Red where the rest of the
/// link is not read, or a horn is read beside a nappe.
fn a_nappe_is_read_only_beside_a_rest_and_no_horn<T: Decide>() {
    let (s, c) = ALPHA.sin_cos();
    for p in apexes::<T>() {
        let tilt = 10f64.to_radians();
        let crossed = vec![
            spur(p, geom_brep::FaceSense::AGAINST),
            whole(p, v(tilt.sin(), tilt.cos(), 0.0)),
            whole(p, v(-tilt.sin(), tilt.cos(), 0.0)),
        ];
        assert_eq!(
            read(p, crossed),
            TouchVerdict::Crossing,
            "two planes crossing at {p:?}"
        );
        // A thorn under a plane and a ball's tangent plane on it, their
        // material below with it: the axis reads inside, but the rest
        // refuses (two whole tangent planes on one plane), and so does
        // the link.
        let ball = geom::Surface::Sphere {
            frame: geom::Frame::new(
                p - v::<T>(0.0, 2.0, 0.0),
                v(0.0, 1.0, 0.0),
                v(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture_at(2.0, geom_core::Tol::witness()),
        };
        let fan = TangentFan::Inside {
            reach: ex(2.0),
            frame: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
        };
        let kissing = vec![
            spur(p, geom_brep::FaceSense::ALONG),
            whole(p, v(0.0, 1.0, 0.0)),
            FaceSector::tangent(
                ball,
                geom_brep::FaceSense::ALONG,
                v(0.0, 1.0, 0.0),
                p,
                fan,
                band(),
            )
            .expect("a ball's tangent plane"),
        ];
        assert_eq!(
            read(p, kissing),
            TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable)),
            "a thorn under a plane and a ball kissing it at {p:?}"
        );
        let e = edges(4);
        let plane = || whole(p, v::<T>(-0.5, 1.0, 0.0).normalize());
        let mut alone = needle(p, [e[0], e[1], e[2]]);
        alone.push(plane());
        let got = read(p, alone);
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "the needle alone at {p:?}: {got:?}"
        );
        // The nappe about `(cos α, −sin α, 0)`, its ruling along `+x`.
        let lobe = TangentPiece::Apex(ApexLobe::of_rulings(
            (
                crate::sector_face::ConeApex::stated(
                    p,
                    unit(c, -s, 0.0),
                    T::from_f64(ALPHA),
                    v(0.0, 0.0, 1.0),
                    geom_brep::FaceSense::AGAINST,
                ),
                Nappe::Opening,
            ),
            carriers(1)[0],
            p,
            [
                (Dir::row(v(1.0, 0.0, 0.0)), e[3]),
                (Dir::row(v(1.0, 0.0, 0.0)), e[3]),
            ],
            true,
        ));
        let mut beside = needle(p, [e[0], e[1], e[2]]);
        beside.extend([lobe, plane()]);
        assert_eq!(
            read(p, beside),
            TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::NoTangentPlane)),
            "a needle along a ruling at {p:?}"
        );
    }
}

/// **Two arcs are one circle only where their bends agree both ways**
/// ([`second_order::one_circle`]): along `−y` in the plane `z = 0`, two
/// circles' arcs bending alike are one circle; bending apart off the
/// plane, or across the ray in it, by twice the escalation at the arm,
/// they are not, and two arcs bending alike that are not both circles'
/// are not. Two rays of unequal reach are read at the shorter one's arm,
/// out to which both are drawn: there a bend twice the escalation apart
/// at the longer reads Zero. Red where either way is not read, an arc of
/// another conic is kept, or the arm is the longer ray's.
fn two_arcs_are_one_circle_only_where_their_bends_agree_both_ways<T: Decide>() {
    let e = band().escalate();
    let rd = metric::Reading::plain(band());
    for p in apexes::<T>() {
        let k = edges(2);
        let at = Dir::row(v::<T>(0.0, -0.2, 0.0));
        let arc = |edge, bend: Vec3<T>, circle| Bound {
            edge,
            line: false,
            circle,
            bend,
            most: bend.norm(),
            runs: None,
        };
        let bend = v::<T>(-1.0 / 0.3, 0.0, 0.0);
        let off = 2.0 * 2.0 * e / 0.04;
        let one = |b: Bound<T>, c: Bound<T>| {
            second_order::one_circle((at, b), (at, c), v(0.0, 0.0, 1.0), rd)
        };
        assert!(
            one(arc(k[0], bend, true), arc(k[1], bend, true)),
            "one circle at {p:?}"
        );
        for (what, apart) in [
            ("off the plane", v(0.0, 0.0, off)),
            ("across the ray", v(off, 0.0, 0.0)),
        ] {
            assert!(
                !one(arc(k[0], bend, true), arc(k[1], bend + apart, true)),
                "bending apart {what} at {p:?}"
            );
        }
        assert!(
            !one(arc(k[0], bend, true), arc(k[1], bend, false)),
            "an arc of no circle at {p:?}"
        );
        // Read at the shorter ray's arm: rays out to `0.02` and `2`, the
        // bends `2·e` apart at the longer arm, so `2e-4·e` at the shorter.
        let (near, far) = (
            Dir::row(v::<T>(0.0, -0.02, 0.0)),
            Dir::row(v::<T>(0.0, -2.0, 0.0)),
        );
        let apart = v::<T>(2.0 * 2.0 * e / 4.0, 0.0, 0.0);
        assert!(
            second_order::one_circle(
                (near, arc(k[0], bend, true)),
                (far, arc(k[1], bend + apart, true)),
                v(0.0, 0.0, 1.0),
                rd,
            ),
            "one circle to the shorter ray's arm at {p:?}"
        );
    }
}

/// **A nappe is whole only where its lobes close round one nappe.** Two
/// lobes of one carrier and sense, the second bounded by the first's edge
/// back in but not by its edge out (either way round), or by its edge out
/// but not its edge back in, leave a sliver of the turn unbounded; two
/// crosswise lobes with a ruling on each nappe bound no sector of either.
/// None is read. Red where either crosswise edge is not read, or a lobe's
/// ruling off the nappe is passed.
fn a_nappe_is_whole_only_where_its_lobes_close_round_one_nappe<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::NoTangentPlane));
    let up = v::<T>(0.0, 1.0, 0.0);
    for p in apexes::<T>() {
        let k = carriers(1)[0];
        let e = edges(3);
        let lobe = |ends: [(Vec3<T>, EdgeKey); 2]| {
            TangentPiece::Apex(ApexLobe::of_rulings(
                (cone(p, geom_brep::FaceSense::AGAINST), Nappe::Mirror),
                k,
                p,
                ends.map(|(d, e)| (Dir::row(d), e)),
                false,
            ))
        };
        let (r0, r1, r2) = (
            ruling::<T>(0.0),
            ruling::<T>(core::f64::consts::PI),
            ruling::<T>(1.9 * core::f64::consts::PI),
        );
        for (what, pair) in [
            (
                "the second short of the first's edge out",
                [[(r0, e[0]), (r1, e[1])], [(r1, e[1]), (r2, e[2])]],
            ),
            (
                "the first short of the second's edge back",
                [[(r2, e[2]), (r1, e[1])], [(r1, e[1]), (r0, e[0])]],
            ),
            (
                "the second short of the first's edge back",
                [[(r0, e[0]), (r1, e[1])], [(r2, e[2]), (r0, e[0])]],
            ),
        ] {
            let [a, b] = pair;
            assert_eq!(
                read(p, vec![lobe(a), lobe(b), whole(p, up)]),
                unread,
                "{what} at {p:?}"
            );
        }
        let other = -ruling::<T>(core::f64::consts::PI);
        let crossed = vec![
            lobe([(r0, e[0]), (other, e[1])]),
            lobe([(other, e[1]), (r0, e[0])]),
            whole(p, up),
        ];
        assert_eq!(read(p, crossed), unread, "a ruling on each nappe at {p:?}");
    }
}

/// **A nappe is read at its shortest ruling's reach, about its own
/// apex's tie.** The cone tipped so its nearest ruling stands twice the
/// escalation under the plane a unit out rests whole a unit out; with its
/// ruling reaching `0.01` it refuses in band, as it does as two halves
/// whose one ruling reaches a unit and the other `0.01`. A needle just past
/// the escalation whose carrier's apex stands `0.9` of the band's zero off
/// the point is read over that tie, and refuses in band. Red where the arm
/// is not the rulings' shortest reach, or a lobe's apex is not tied.
fn a_nappe_is_read_at_its_shortest_ruling_about_its_apexs_tie<T: Decide>() {
    let (e, zero) = (band().escalate(), band().zero());
    let up = v::<T>(0.0, 1.0, 0.0);
    let in_band = TouchVerdict::Unread(TouchUnread::InBand);
    let gamma = core::f64::consts::FRAC_PI_2 - ALPHA - (2.0 * e).asin();
    for p in apexes::<T>() {
        let got = read(
            p,
            vec![tipped_by(p, gamma, 1.0, Vec3::zero()), whole(p, up)],
        );
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "a unit out at {p:?}: {got:?}"
        );
        assert_eq!(
            read(
                p,
                vec![tipped_by(p, gamma, 0.01, Vec3::zero()), whole(p, up)]
            ),
            in_band,
            "reaching 0.01 at {p:?}"
        );
        let (k, ed) = (carriers(1)[0], edges(2));
        let (a, b) = (
            tipped_ruling::<T>(gamma, 1.0),
            tipped_ruling::<T>(gamma, -1.0) * T::from_f64(0.01),
        );
        let lobe = |ends: [(Vec3<T>, EdgeKey); 2]| {
            TangentPiece::Apex(ApexLobe::of_rulings(
                (tipped_cone(p, gamma, Vec3::zero()), Nappe::Opening),
                k,
                p,
                ends.map(|(d, e)| (Dir::row(d), e)),
                false,
            ))
        };
        let halves = vec![
            lobe([(a, ed[0]), (b, ed[1])]),
            lobe([(b, ed[1]), (a, ed[0])]),
            whole(p, up),
        ];
        assert_eq!(read(p, halves), in_band, "halves of unequal reach at {p:?}");
        let past = core::f64::consts::FRAC_PI_2 - ALPHA - (e + zero).asin();
        let got = read(p, vec![tipped_by(p, past, 1.0, Vec3::zero()), whole(p, up)]);
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "just past at {p:?}: {got:?}"
        );
        let off = v::<T>(0.0, 0.0, 0.9 * zero);
        assert_eq!(
            read(p, vec![tipped_by(p, past, 1.0, off), whole(p, up)]),
            in_band,
            "the apex off by its tie at {p:?}"
        );
    }
}

/// **A nappe its rulings leave in band of its own axis's plane refuses
/// in band.** A needle whose half-angle is half the band's zero short of
/// a quarter turn (`1e-10` at the default band), under a whole plane: its rulings stand in band of the plane
/// square to its axis, whole as one spur or as two halves. Read there,
/// not left unread as no nappe. Red where a ruling in band is taken for
/// one on the other nappe.
fn a_nappe_near_flat_refuses_in_band<T: Decide>() {
    let alpha = core::f64::consts::FRAC_PI_2 - 0.5 * band().zero();
    let (s, c) = alpha.sin_cos();
    let at = |phi: f64| v::<T>(s * phi.cos(), -c, s * phi.sin());
    let in_band = TouchVerdict::Unread(TouchUnread::InBand);
    for p in apexes::<T>() {
        let (k, e) = (carriers(1)[0], edges(2));
        let lobe = |ends: [(Vec3<T>, EdgeKey); 2], spur| {
            TangentPiece::Apex(ApexLobe::of_rulings(
                (
                    crate::sector_face::ConeApex {
                        slope: geom::ConeSlope::fixture_half_angle(T::from_f64(alpha)),
                        ..cone(p, geom_brep::FaceSense::AGAINST)
                    },
                    Nappe::Mirror,
                ),
                k,
                p,
                ends.map(|(d, e)| (Dir::row(d), e)),
                spur,
            ))
        };
        let up = v::<T>(0.0, 1.0, 0.0);
        let (a, b) = (at(0.0), at(core::f64::consts::PI));
        assert_eq!(
            read(p, vec![lobe([(a, e[0]), (a, e[0])], true), whole(p, up)]),
            in_band,
            "a near-flat spur at {p:?}"
        );
        assert_eq!(
            read(
                p,
                vec![
                    lobe([(a, e[0]), (b, e[1])], false),
                    lobe([(b, e[1]), (a, e[0])], false),
                    whole(p, up),
                ]
            ),
            in_band,
            "near-flat halves at {p:?}"
        );
        // With a spline for its seam nothing is read off an edge, and the
        // cone's own ruling tells.
        for short in [0.5, 3.0] {
            let alpha = core::f64::consts::FRAC_PI_2 - short * band().zero();
            let flat = |sense| {
                TangentPiece::Apex(ApexLobe {
                    cone: crate::sector_face::ConeApex {
                        slope: geom::ConeSlope::fixture_half_angle(T::from_f64(alpha)),
                        ..cone(p, sense)
                    },
                    carrier: k,
                    vertex: p,
                    nappe: Nappe::Mirror,
                    ends: [(Dir::row(v(1.0, 0.0, 0.0)), e[0]); 2],
                    along: [false; 2],
                    spur: true,
                })
            };
            // A thorn alone has no plane whose side would be in band.
            for link in [
                vec![flat(geom_brep::FaceSense::ALONG)],
                vec![flat(geom_brep::FaceSense::AGAINST), whole(p, up)],
            ] {
                let got = read(p, link);
                assert_eq!(got, in_band, "{short} short of flat, on a spline, at {p:?}");
            }
        }
    }
}

/// A whole nappe at `p` as one spur corner: half-angle `alpha`, its axis
/// turned `gamma` off `−y` toward `+x`, of `Face::sense` `sense` (a thorn
/// where set), its ruling toward `+z` scaled to `reach`, its carrier's
/// apex `off` from `p`; its carrier and its edge the `key`th keys, so
/// two nappes of one link are two carriers, as two cones' are.
fn nappe_by<T: Decide>(
    p: Point3<T>,
    key: usize,
    (alpha, gamma): (f64, f64),
    sense: geom_brep::FaceSense,
    reach: f64,
    off: Vec3<T>,
) -> TangentPiece<T> {
    let (e, k) = (edges(key + 1)[key], carriers(key + 1)[key]);
    let (s, c) = alpha.sin_cos();
    let along = v::<T>(c * gamma.sin(), -c * gamma.cos(), s) * T::from_f64(reach);
    TangentPiece::Apex(ApexLobe::of_rulings(
        // The carrier's axis points off the nappe.
        (
            crate::sector_face::ConeApex::stated(
                p + off,
                unit(-gamma.sin(), gamma.cos(), 0.0),
                T::from_f64(alpha),
                v(0.0, 0.0, 1.0),
                sense,
            ),
            Nappe::Mirror,
        ),
        k,
        p,
        [(Dir::row(along), e), (Dir::row(along), e)],
        true,
    ))
}

/// [`nappe_by`] a unit out, its apex at `p`; `alpha` and `gamma` in degrees.
fn nappe<T: Decide>(
    p: Point3<T>,
    key: usize,
    alpha: f64,
    gamma: f64,
    sense: geom_brep::FaceSense,
) -> TangentPiece<T> {
    nappe_by(
        p,
        key,
        (alpha.to_radians(), gamma.to_radians()),
        sense,
        1.0,
        Vec3::zero(),
    )
}

/// **Nappes apart or nested rest where their kinds alternate.** The wider
/// cone less the narrower, near-coaxial (a needle of void in a thorn, the
/// near-coaxial `b ∖ a` of two cones through one apex), rests alone, with
/// the thorn in two halves, and under a plane's material; so do a thorn
/// in a needle in the plane's material, a thorn in a needle in a thorn,
/// two thorns apart, and the two nappes of one carrier apex to apex. A
/// nappe nested in one of its own kind, at any depth, or an outer one on
/// the wrong side of the rest's material, winds a third value: a
/// crossing. Two nappes with rulings of one on both sides of the other
/// cross, read by the far ruling outside or, for each of two nappes
/// 20° and 60° wide and 75° apart, behind the other's axis plane. A
/// needle inside no nappe with no rest round it is not read. Red
/// where a second nappe is not read, the nesting is read the wrong way
/// round or by the wrong nappe, a nappe inside another is read against
/// the rest, or two nappes that cross pass.
fn nappes_apart_or_nested_rest_where_their_kinds_alternate<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::NoTangentPlane));
    let up = v::<T>(0.0, 1.0, 0.0);
    let (thorn, needle) = (true, false);
    for p in apexes::<T>() {
        // Each nappe on its own carrier and edge, past the halves' two.
        let keys = core::cell::Cell::new(2);
        let n = |alpha: f64, gamma: f64, sense: geom_brep::FaceSense| {
            keys.set(keys.get() + 1);
            nappe(p, keys.get(), alpha, gamma, sense)
        };
        let k = carriers(1)[0];
        let halved: Vec<_> = halves(p, core::f64::consts::PI, [k, k], [thorn; 2])
            .into_iter()
            .chain([n(10.0, 1.0, geom_brep::FaceSense::of_same_sense(needle))])
            .collect();
        for (what, pieces) in [
            (
                "a needle in a thorn",
                vec![
                    n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(20.0, 1.0, geom_brep::FaceSense::of_same_sense(needle)),
                ],
            ),
            (
                "a needle in a thorn, the needle first",
                vec![
                    n(20.0, 1.0, geom_brep::FaceSense::of_same_sense(needle)),
                    n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                ],
            ),
            ("a needle in a thorn in two halves", halved),
            (
                "a needle in a thorn under the plane's material",
                vec![
                    n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(20.0, 1.0, geom_brep::FaceSense::of_same_sense(needle)),
                    whole(p, -up),
                ],
            ),
            (
                "a thorn in a needle in the plane's material",
                vec![
                    n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(needle)),
                    n(20.0, 1.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    whole(p, up),
                ],
            ),
            (
                "a thorn in a needle in a thorn",
                vec![
                    n(10.0, 2.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(30.0, 1.0, geom_brep::FaceSense::of_same_sense(needle)),
                ],
            ),
            (
                "two thorns apart",
                vec![
                    n(30.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(20.0, 90.0, geom_brep::FaceSense::of_same_sense(thorn)),
                ],
            ),
            (
                "two thorns apex to apex",
                vec![
                    n(30.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(30.0, 180.0, geom_brep::FaceSense::of_same_sense(thorn)),
                ],
            ),
            (
                "two needles apart in the plane's material",
                vec![
                    n(30.0, -40.0, geom_brep::FaceSense::of_same_sense(needle)),
                    n(20.0, 40.0, geom_brep::FaceSense::of_same_sense(needle)),
                    whole(p, up),
                ],
            ),
        ] {
            let got = read(p, pieces);
            assert!(
                matches!(got, TouchVerdict::Rest(_)),
                "{what} at {p:?}: {got:?}"
            );
        }
        for (what, pieces) in [
            (
                "a thorn in a thorn",
                vec![
                    n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(20.0, 1.0, geom_brep::FaceSense::of_same_sense(thorn)),
                ],
            ),
            (
                "a needle in a needle in the plane's material",
                vec![
                    n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(needle)),
                    n(20.0, 1.0, geom_brep::FaceSense::of_same_sense(needle)),
                    whole(p, up),
                ],
            ),
            (
                "a needle in a needle in a thorn",
                vec![
                    n(10.0, 2.0, geom_brep::FaceSense::of_same_sense(needle)),
                    n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(30.0, 1.0, geom_brep::FaceSense::of_same_sense(needle)),
                ],
            ),
            (
                "a needle in a thorn inside the plane's material",
                vec![
                    n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(20.0, 1.0, geom_brep::FaceSense::of_same_sense(needle)),
                    whole(p, up),
                ],
            ),
            (
                "a thorn apart from a needle in the plane's material, itself inside it",
                vec![
                    n(30.0, -40.0, geom_brep::FaceSense::of_same_sense(needle)),
                    n(20.0, 40.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    whole(p, up),
                ],
            ),
            (
                "two nappes across each other",
                vec![
                    n(30.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(30.0, 30.0, geom_brep::FaceSense::of_same_sense(needle)),
                ],
            ),
            (
                "two nappes across each other, the other first",
                vec![
                    n(30.0, 30.0, geom_brep::FaceSense::of_same_sense(needle)),
                    n(30.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                ],
            ),
            (
                "a wide nappe across a narrow one, its far ruling behind the narrow one's axis plane",
                vec![
                    n(20.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(60.0, 75.0, geom_brep::FaceSense::of_same_sense(thorn)),
                ],
            ),
        ] {
            assert_eq!(read(p, pieces), TouchVerdict::Crossing, "{what} at {p:?}");
        }
        assert_eq!(
            read(
                p,
                vec![
                    n(30.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(20.0, 90.0, geom_brep::FaceSense::of_same_sense(needle))
                ]
            ),
            unread,
            "a needle apart from a thorn, no rest round it, at {p:?}"
        );
        assert_eq!(
            read(
                p,
                vec![
                    n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(needle)),
                    n(20.0, 1.0, geom_brep::FaceSense::of_same_sense(thorn))
                ]
            ),
            unread,
            "a thorn in a needle, no rest round the needle, at {p:?}"
        );
    }
}

/// **Two nappes in band of each other refuse in band**, and every nappe
/// is read against every plane. A needle nested in a thorn with its far
/// ruling half the escalation inside the thorn's nappe at the arm, or two
/// thorns with their near rulings half the escalation apart, refuses in
/// band, as do two nappes tangent along a ruling, inside or outside, and
/// one cone's nappe twice; twice the escalation rests. The arm is the
/// lobes' least reach: a nested pair twice the escalation inside a unit
/// out refuses in band where one ruling reaches `0.01`; and a needle
/// whose carrier's apex stands off the point by `0.9` of the band's zero,
/// just past the escalation inside, is read over that tie and refuses in
/// band. A plane tangent to the second of two nappes refuses in band,
/// and one through its axis crosses. Red where the far or near ruling is
/// not the one read, the arm is not the least reach, a tie is not
/// charged, or only the first nappe is read against the planes.
fn two_nappes_in_band_of_each_other_refuse_in_band<T: Decide>() {
    let (e, zero) = (band().escalate(), band().zero());
    let in_band = TouchVerdict::Unread(TouchUnread::InBand);
    let (thorn, needle) = (true, false);
    let up = v::<T>(0.0, 1.0, 0.0);
    for p in apexes::<T>() {
        // Each nappe on its own carrier and edge, past the halves' two.
        let keys = core::cell::Cell::new(2);
        let n = |alpha: f64, gamma: f64, sense: geom_brep::FaceSense| {
            keys.set(keys.get() + 1);
            nappe(p, keys.get(), alpha, gamma, sense)
        };
        for (frac, rests) in [(0.5, false), (2.0, true)] {
            let slip = (frac * e).asin().to_degrees();
            for (what, pieces) in [
                (
                    "a needle's far ruling inside a thorn",
                    vec![
                        n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                        n(
                            20.0,
                            30.0 - slip,
                            geom_brep::FaceSense::of_same_sense(needle),
                        ),
                    ],
                ),
                (
                    "two thorns' near rulings apart",
                    vec![
                        n(30.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                        n(
                            20.0,
                            50.0 + slip,
                            geom_brep::FaceSense::of_same_sense(thorn),
                        ),
                    ],
                ),
            ] {
                let got = read(p, pieces);
                if rests {
                    assert!(
                        matches!(got, TouchVerdict::Rest(_)),
                        "{what} by {frac} of the escalation at {p:?}: {got:?}"
                    );
                } else {
                    assert_eq!(got, in_band, "{what} by {frac} of the escalation at {p:?}");
                }
            }
        }
        for (what, pieces) in [
            (
                "tangent inside along a ruling",
                vec![
                    n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(20.0, 30.0, geom_brep::FaceSense::of_same_sense(needle)),
                ],
            ),
            (
                "tangent outside along a ruling",
                vec![
                    n(30.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(20.0, 50.0, geom_brep::FaceSense::of_same_sense(thorn)),
                ],
            ),
            (
                "one nappe twice",
                vec![
                    n(30.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                    n(30.0, 0.0, geom_brep::FaceSense::of_same_sense(needle)),
                ],
            ),
            (
                "a plane tangent to the second nappe",
                vec![
                    n(20.0, -60.0, geom_brep::FaceSense::of_same_sense(needle)),
                    n(30.0, 60.0, geom_brep::FaceSense::of_same_sense(needle)),
                    whole(p, up),
                ],
            ),
        ] {
            assert_eq!(read(p, pieces), in_band, "{what} at {p:?}");
        }
        assert_eq!(
            read(
                p,
                vec![
                    n(20.0, -40.0, geom_brep::FaceSense::of_same_sense(needle)),
                    n(30.0, 0.0, geom_brep::FaceSense::of_same_sense(needle)),
                    whole(p, v(1.0, 0.0, 0.0))
                ]
            ),
            TouchVerdict::Crossing,
            "a plane through the second nappe's axis at {p:?}"
        );
        let by = |frac: f64, reach: f64, off: Vec3<T>| {
            let gamma = 30f64.to_radians() - (frac * e).asin();
            vec![
                n(50.0, 0.0, geom_brep::FaceSense::of_same_sense(thorn)),
                nappe_by(
                    p,
                    1,
                    (20f64.to_radians(), gamma),
                    geom_brep::FaceSense::of_same_sense(needle),
                    reach,
                    off,
                ),
            ]
        };
        assert_eq!(
            read(p, by(2.0, 0.01, Vec3::zero())),
            in_band,
            "a nested ruling reaching 0.01 at {p:?}"
        );
        let past = (e + zero) / e;
        let got = read(p, by(past, 1.0, Vec3::zero()));
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "just past the escalation at {p:?}: {got:?}"
        );
        assert_eq!(
            read(p, by(past, 1.0, v(0.0, 0.0, 0.9 * zero))),
            in_band,
            "the needle's apex off by its tie at {p:?}"
        );
    }
}

#[test]
fn nappes_apart_or_nested_rest_where_their_kinds_alternate_f64() {
    nappes_apart_or_nested_rest_where_their_kinds_alternate::<f64>();
}

#[test]
fn nappes_apart_or_nested_rest_where_their_kinds_alternate_interval() {
    nappes_apart_or_nested_rest_where_their_kinds_alternate::<Interval>();
}

#[test]
fn two_nappes_in_band_of_each_other_refuse_in_band_f64() {
    two_nappes_in_band_of_each_other_refuse_in_band::<f64>();
}

#[test]
fn two_nappes_in_band_of_each_other_refuse_in_band_interval() {
    two_nappes_in_band_of_each_other_refuse_in_band::<Interval>();
}

#[test]
fn a_nappe_off_every_plane_is_the_thorn_or_needle_it_bounds_f64() {
    a_nappe_off_every_plane_is_the_thorn_or_needle_it_bounds::<f64>();
}

#[test]
fn a_nappe_off_every_plane_is_the_thorn_or_needle_it_bounds_interval() {
    a_nappe_off_every_plane_is_the_thorn_or_needle_it_bounds::<Interval>();
}

#[test]
fn a_plane_the_nappe_does_not_keep_off_crosses_it_or_refuses_f64() {
    a_plane_the_nappe_does_not_keep_off_crosses_it_or_refuses::<f64>();
}

#[test]
fn a_plane_the_nappe_does_not_keep_off_crosses_it_or_refuses_interval() {
    a_plane_the_nappe_does_not_keep_off_crosses_it_or_refuses::<Interval>();
}

#[test]
fn two_arcs_of_one_circle_are_kept_as_one_f64() {
    two_arcs_of_one_circle_are_kept_as_one::<f64>();
}

#[test]
fn two_arcs_of_one_circle_are_kept_as_one_interval() {
    two_arcs_of_one_circle_are_kept_as_one::<Interval>();
}

#[test]
fn a_nappe_is_read_only_beside_a_rest_and_no_horn_f64() {
    a_nappe_is_read_only_beside_a_rest_and_no_horn::<f64>();
}

#[test]
fn a_nappe_is_read_only_beside_a_rest_and_no_horn_interval() {
    a_nappe_is_read_only_beside_a_rest_and_no_horn::<Interval>();
}

#[test]
fn two_arcs_are_one_circle_only_where_their_bends_agree_both_ways_f64() {
    two_arcs_are_one_circle_only_where_their_bends_agree_both_ways::<f64>();
}

#[test]
fn two_arcs_are_one_circle_only_where_their_bends_agree_both_ways_interval() {
    two_arcs_are_one_circle_only_where_their_bends_agree_both_ways::<Interval>();
}

#[test]
fn a_nappe_is_whole_only_where_its_lobes_close_round_one_nappe_f64() {
    a_nappe_is_whole_only_where_its_lobes_close_round_one_nappe::<f64>();
}

#[test]
fn a_nappe_is_whole_only_where_its_lobes_close_round_one_nappe_interval() {
    a_nappe_is_whole_only_where_its_lobes_close_round_one_nappe::<Interval>();
}

#[test]
fn a_nappe_is_read_at_its_shortest_ruling_about_its_apexs_tie_f64() {
    a_nappe_is_read_at_its_shortest_ruling_about_its_apexs_tie::<f64>();
}

#[test]
fn a_nappe_is_read_at_its_shortest_ruling_about_its_apexs_tie_interval() {
    a_nappe_is_read_at_its_shortest_ruling_about_its_apexs_tie::<Interval>();
}

#[test]
fn a_nappe_near_flat_refuses_in_band_f64() {
    a_nappe_near_flat_refuses_in_band::<f64>();
}

#[test]
fn a_nappe_near_flat_refuses_in_band_interval() {
    a_nappe_near_flat_refuses_in_band::<Interval>();
}

#[test]
fn a_splines_slope_at_the_apex_does_not_say_which_half_f64() {
    a_splines_slope_at_the_apex_does_not_say_which_half::<f64>();
}

#[test]
fn a_splines_slope_at_the_apex_does_not_say_which_half_interval() {
    a_splines_slope_at_the_apex_does_not_say_which_half::<Interval>();
}
