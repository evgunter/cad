//! **Two faces along a recorded touch line, at an end of the line that no
//! face closes** ([`Link::cut_at_touches`], [`second_order::lenses`]): a
//! plate and a rod standing on `z = 0`, tangent along `+z` from `p`. The
//! plate's side lies on `y = 0` and the rod of radius 1 beyond it, the
//! plate's edge a line along `x` and the rod's an arc bending to `+y`. Each
//! row at the origin and a kilometre off it, as written and turned off every
//! axis ([`v`]), in `f64` and in `Interval`.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom_core::Tol;

use super::*;
use crate::SurfaceKey;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance is a band")
}

thread_local! {
    /// Whether the row running here stands turned ([`v`]).
    static TURNED: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// The one door every direction and offset of a row is built by: `(x, y, z)`,
/// turned ([`geom_core::test_support::askew`]) where the row is run so.
fn v<T: Real>(x: f64, y: f64, z: f64) -> Vec3<T> {
    let mut w = Vec3::new(x, y, z);
    if TURNED.get() {
        w = geom_core::test_support::askew(1.1).transform_vec(w);
    }
    Vec3::new(T::from_f64(w.x), T::from_f64(w.y), T::from_f64(w.z))
}

/// `row` as written, then turned.
fn both_ways(row: fn()) {
    for turned in [false, true] {
        TURNED.set(turned);
        row();
    }
    TURNED.set(false);
}

fn apexes<T: Real>() -> [Point3<T>; 2] {
    [Point3::origin(), Point3::origin() + v(500.0, -250.0, 125.0)]
}

/// [`apexes`] of the rows of [`hang`], the far one brought in to 50 m at an ε
/// of 1e-12. Half a kilometre off and turned, a ray read there in `Interval` is
/// half that ε wide, and the ray square to it that a whole plane is wedged at
/// ([`FaceSector::cut_whole_at`]) wider: laid against the wall's own, it reads
/// in band, and the link refuses undecided.
fn hung_apexes<T: Real>() -> [Point3<T>; 2] {
    let nearer = (Tol::witness().eps() * 1e11).min(1.0);
    let off = v(500.0 * nearer, -250.0 * nearer, 125.0 * nearer);
    [Point3::origin(), Point3::origin() + off]
}

/// `N` distinct keys.
fn keys<K: slotmap::Key, const N: usize>() -> [K; N] {
    let mut minted = slotmap::SlotMap::<K, ()>::with_key();
    [(); N].map(|()| minted.insert(()))
}

/// `N` distinct keys, none of them one of [`stand`]'s: every map mints the
/// same first keys, and a sheet added to the four must share no edge or
/// surface with them.
fn added<K: slotmap::Key, const N: usize>() -> [K; N] {
    let mut minted = slotmap::SlotMap::<K, ()>::with_key();
    for _ in 0..4 {
        minted.insert(());
    }
    [(); N].map(|()| minted.insert(()))
}

fn plane<T: Real>(p: Point3<T>, m: Vec3<T>, u: Vec3<T>) -> geom::Surface<T> {
    geom::Surface::Plane {
        frame: geom::Frame::new(p, m, u),
    }
}

/// An edge bending by `bend` at the point, a line where it does not.
fn edge<T: Real>(edge: EdgeKey, bend: f64) -> Bound<T> {
    Bound {
        edge: Along::Edge(edge),
        line: bend == 0.0,
        circle: false,
        bend: v(0.0, bend, 0.0),
    }
}

/// The half plane at `p` left of `along` about `m`, a metre of a face on
/// `surface`, bounded by `edge`.
fn half<T: Decide>(
    p: Point3<T>,
    surface: geom::Surface<T>,
    (m, along): (Vec3<T>, Vec3<T>),
    edge: Bound<T>,
    on: SurfaceKey,
) -> TangentPiece<T> {
    let fan = TangentFan::Edge {
        along: UnitVec3::squared(along),
        reach: geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::one())),
        edge,
        ends: None,
    };
    // A cylinder's frame normal points off its axis, as the rod's wall does.
    let sense = geom_brep::FaceSense::ALONG;
    FaceSector::tangent(surface, sense, m, p, fan, band())
        .expect("a half plane")
        .on_surface(on)
}

/// The corner at `p` from `d0` round to `d1` about `d0 × d1`, both square
/// to their edges `ends`' bends, on `surface`.
fn corner<T: Decide>(
    p: Point3<T>,
    surface: geom::Surface<T>,
    (d0, d1): (Vec3<T>, Vec3<T>),
    ends: [Bound<T>; 2],
    on: SurfaceKey,
) -> TangentPiece<T> {
    let fan = TangentFan::Corner {
        d0: Dir::row(d0),
        d1: Dir::row(d1),
        bounds: ends,
        spur: false,
    };
    let sense = geom_brep::FaceSense::ALONG;
    FaceSector::tangent(surface, sense, d0.cross(d1).normalize(), p, fan, band())
        .expect("a corner")
        .on_surface(on)
}

/// The four faces about `p`, in turn the plate's side, its underside, the
/// rod's wall and its underside, the rod standing `up` above the plate's
/// foot. The undersides are on one surface where `one`.
fn stand<T: Decide>(p: Point3<T>, up: f64, one: bool) -> Vec<TangentPiece<T>> {
    let ([e, a], [side, under, wall, own]) = (keys(), keys());
    let (x, y, z) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
    let q: Point3<T> = p + v(0.0, 0.0, up);
    let rod = geom::Surface::Cylinder {
        frame: geom::Frame::new(q + y, z, -y),
        radius: geom::Radius::fixture_at(1.0, Tol::witness()),
    };
    let foot = if one { under } else { own };
    vec![
        half(p, plane(p, y, x), (y, -x), edge(e, 0.0), side),
        half(p, plane(p, -z, x), (-z, x), edge(e, 0.0), under),
        half(q, rod, (-y, x), edge(a, 1.0), wall),
        half(q, plane(q, -z, x), (-z, -x), edge(a, 1.0), foot),
    ]
}

/// The verdict over `pieces` about `p`, a record's touch line along `+z`
/// between the pieces of index `touch` where it names two.
fn read<T: Decide>(
    p: Point3<T>,
    pieces: Vec<TangentPiece<T>>,
    touch: Option<[usize; 2]>,
) -> TouchVerdict {
    let faces: [FaceKey; 8] = keys();
    let named = faces[..pieces.len()].to_vec();
    let along = Dir::to_far(p, p + v(0.0, 0.0, 1.0)).expect("a metre");
    let touches: Vec<_> = touch
        .into_iter()
        .map(|t| TouchRay {
            faces: t.map(|k| faces[k]),
            along,
        })
        .collect();
    Link::of_tangent(p, pieces)
        .and_then(|link| link.cut_at_touches(named, &touches, band()))
        .map_or_else(TouchVerdict::from, |link| {
            rest::one_material_tangent(&link, band())
        })
}

/// A plate that holds `p` inside its side, and a rod against it that ends
/// there, its material above `p`: the plate's side whole, the rod's wall
/// `wall` and its underside. The two walls touch along `+z`.
fn hang<T: Decide>(p: Point3<T>, wall: geom::Surface<T>) -> Vec<TangentPiece<T>> {
    let flat = plane(p, v(0.0, 1.0, 0.0), v(1.0, 0.0, 0.0));
    hang_on(p, (flat, geom_brep::FaceSense::ALONG), wall)
}

/// A face's surface, and its sense on it.
type Wall<T> = (geom::Surface<T>, geom_brep::FaceSense);

/// [`hang`], on a face of any surface about `p` with its outward normal `+y`
/// there, its sense given.
fn hang_on<T: Decide>(
    p: Point3<T>,
    (on, sense): Wall<T>,
    wall: geom::Surface<T>,
) -> Vec<TangentPiece<T>> {
    let ([a], [side, own, under]) = (keys(), keys());
    let (x, y, z) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
    let fan = TangentFan::Inside {
        reach: geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::one())),
        frame: [x, y, z],
    };
    let whole = FaceSector::tangent(on, sense, y, p, fan, band())
        .expect("a whole sheet")
        .on_surface(side);
    vec![
        whole,
        half(p, wall, (-y, x), edge(a, 1.0), own),
        half(p, plane(p, -z, x), (-z, -x), edge(a, 1.0), under),
    ]
}

/// The rod's wall of [`hang`]: radius 1, its axis along `z`.
fn round<T: Real>(p: Point3<T>) -> geom::Surface<T> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(p + v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)),
        radius: geom::Radius::fixture_at(1.0, Tol::witness()),
    }
}

/// The wall of a rod of radius `r` that [`hang`]'s rod touches from outside,
/// its axis along `z` behind the wall, and its sense.
fn rod_wall<T: Real>(p: Point3<T>, r: f64) -> Wall<T> {
    let wall = geom::Surface::Cylinder {
        frame: geom::Frame::new(p + v(0.0, -r, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)),
        radius: geom::Radius::fixture_at(r, Tol::witness()),
    };
    (wall, geom_brep::FaceSense::ALONG)
}

/// The wall of a bore of radius `r` that [`hang`]'s rod, of radius 1, stands
/// in, and its sense.
fn bore_wall<T: Real>(p: Point3<T>, r: f64) -> Wall<T> {
    let wall = geom::Surface::Cylinder {
        frame: geom::Frame::new(p + v(0.0, r, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)),
        radius: geom::Radius::fixture_at(r, Tol::witness()),
    };
    (wall, geom_brep::FaceSense::AGAINST)
}

/// A wall of [`hang`]'s that holds `z` to second order and passes through the
/// plate on the `−x` side of it alone: a saddle, the inner side of a ring of
/// radii 4 and 1, turned to bend neither way along `z`. Its rise off the plate
/// at `(x, z)` is `x²/3 + 0.577·xz`.
fn saddle<T: Real>(p: Point3<T>) -> geom::Surface<T> {
    let h = 0.75_f64.sqrt();
    geom::Surface::Torus {
        frame: geom::Frame::new(p + v(0.0, -3.0, 0.0), v(h, 0.0, 0.5), v(0.0, 1.0, 0.0)),
        ring: geom::RingTorus::fixture_at(4.0, 1.0, Tol::witness()),
    }
}

/// [`read`] of a touch between pieces 0 and 1, a whole plane parted behind the
/// line `degrees` off the ray opposite it.
fn read_parted<T: Decide>(
    p: Point3<T>,
    pieces: Vec<TangentPiece<T>>,
    degrees: f64,
) -> TouchVerdict {
    let faces: [FaceKey; 8] = keys();
    let touch = TouchRay {
        faces: [faces[0], faces[1]],
        along: Dir::to_far(p, p + v(0.0, 0.0, 1.0)).expect("a metre"),
    };
    let (sin, cos) = degrees.to_radians().sin_cos();
    let count = pieces.len();
    let behind = |r: Dir<T>| Dir::on_face(UnitVec3::squared(v(sin, 0.0, -cos)), r.arm());
    Link::of_tangent(p, pieces)
        .and_then(|link| link.cut_behind(faces[..count].to_vec(), &[touch], behind, band()))
        .map_or_else(TouchVerdict::from, |link| {
            rest::one_material_tangent(&link, band())
        })
}

fn rests(verdict: &TouchVerdict) -> bool {
    matches!(verdict, TouchVerdict::Rest(_))
}

/// The plate's side and the rod's wall, by their places in [`stand`].
const TOUCH: Option<[usize; 2]> = Some([0, 2]);

/// **The recorded touch's end on the floor rests, and only it**: with the
/// record's own two faces cut along the line it is one material; with no
/// record, or one that names an underside in either wall's place, nothing is
/// cut and the two walls stay on each other. Red where the cut is taken from
/// two sheets on one plane, or from a face the record does not name, or an
/// end between two edges is read as no pair.
fn a_recorded_end_on_the_floor_rests<T: Decide>() {
    for p in apexes::<T>() {
        let got = read(p, stand(p, 0.0, true), TOUCH);
        assert!(rests(&got), "recorded: {got:?}");
        for other in [None, Some([1, 2]), Some([0, 3])] {
            let got = read(p, stand(p, 0.0, true), other);
            assert!(matches!(got, TouchVerdict::Unread(_)), "{other:?}: {got:?}");
        }
    }
}

/// **Two undersides are one sheet by their surface, never by how near their
/// planes stand**: on surfaces of their own the end refuses, the rod's foot
/// level with the plate's, 3 ε over it and 30 ε over it. Red where the two
/// are joined by comparing their planes.
fn undersides_on_two_surfaces_refuse<T: Decide>() {
    let eps = Tol::witness().eps();
    for p in apexes::<T>() {
        for up in [0.0, 3.0 * eps, 30.0 * eps] {
            let got = read(p, stand(p, up, false), TOUCH);
            assert!(matches!(got, TouchVerdict::Unread(_)), "{up}: {got:?}");
        }
    }
}

/// **An open end with another edge in its mouth refuses**: two rods standing
/// on one floor, tangent along a line that ends there, their feet's rims
/// bending apart, rest; a wedge of material under the floor, its straight edge
/// along the ray between the two rims, refuses at either end, and so with that
/// edge a touch line's in its place, this touch's or another's. Red where a
/// sheet that is a face of neither rim is passed at an open end, or one cut by
/// any touch line is.
fn an_edge_across_the_open_end_refuses<T: Decide>() {
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let [near, far] = apexes::<T>();
    let ([own], [side, under]) = (keys(), keys());
    let ([e], [left, right]) = (added(), added());
    // [`stand`] with the plate a rod of its own radius, its axis along `−y`.
    let rods = |p: Point3<T>| {
        let (x, y, z) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
        let rod = geom::Surface::Cylinder {
            frame: geom::Frame::new(p - y, z, y),
            radius: geom::Radius::fixture_at(1.0, Tol::witness()),
        };
        let mut pieces = stand(p, 0.0, true);
        let (wall, foot) = (pieces.remove(2), pieces.remove(2));
        vec![
            half(p, rod, (y, -x), edge(own, -1.0), side),
            half(p, plane(p, -z, x), (-z, x), edge(own, -1.0), under),
            wall,
            foot,
        ]
    };
    for (p, along) in [
        (near, Along::Edge(e)),
        (far, Along::Edge(e)),
        (near, Along::Touch(0)),
        (near, Along::Touch(1)),
    ] {
        let got = read(p, rods(p), TOUCH);
        assert!(rests(&got), "no wedge: {got:?}");
        let x = v(1.0, 0.0, 0.0);
        let (l, r) = (v(0.0, -h, h), v(0.0, h, h));
        let straight = || Bound {
            edge: along,
            ..edge(e, 0.0)
        };
        let mut pieces = rods(p);
        pieces.push(half(p, plane(p, l, x), (l, -x), straight(), left));
        pieces.push(half(p, plane(p, r, x), (r, x), straight(), right));
        let got = read(p, pieces, TOUCH);
        assert!(matches!(got, TouchVerdict::Unread(_)), "{along:?}: {got:?}");
    }
}

/// The link of `pieces` cut along the touch line of [`stand`]'s two walls.
fn cut<T: Decide>(
    p: Point3<T>,
    pieces: Vec<TangentPiece<T>>,
) -> Result<Link<T, Dir<T>>, TouchUnread> {
    let faces: [FaceKey; 8] = keys();
    let touch = TouchRay {
        faces: [faces[0], faces[2]],
        along: Dir::to_far(p, p + v(0.0, 0.0, 1.0)).expect("a metre"),
    };
    let named = faces[..pieces.len()].to_vec();
    Link::of_tangent(p, pieces)?.cut_at_touches(named, &[touch], band())
}

/// That the two walls are not cut among `pieces`, by the cut's own refusal
/// and not a later reading's.
fn assert_not_cut<T: Decide>(p: Point3<T>, pieces: Vec<TangentPiece<T>>) {
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let got = cut(p, pieces).map(|_| ());
    assert_eq!(got, Err(unread));
}

/// **Two touch lines that end at one point are two**: [`stand`]'s link cut
/// along its line rests; with the rod's wall cut by another line there, on
/// the same ray, its open end is one no record of the two walls names. Red
/// where any touch line's bound passes for any other's.
fn two_touch_lines_at_one_point_are_not_one<T: Decide>() {
    for p in apexes::<T>() {
        let mut link = cut(p, stand(p, 0.0, true)).expect("cut");
        let got = rest::one_material_tangent(&link, band());
        assert!(rests(&got), "one line: {got:?}");
        let mut other = 0;
        for face in &mut link.faces {
            let curved = matches!(face.surface, geom::Surface::Cylinder { .. });
            let bounds = face.tangent.as_mut().and_then(|t| t.bounds.as_mut());
            for bound in bounds.into_iter().flatten().filter(|_| curved) {
                if bound.edge == Along::Touch(0) {
                    bound.edge = Along::Touch(1);
                    other += 1;
                }
            }
        }
        assert_eq!(other, 2, "the wall's two sides");
        let got = rest::one_material_tangent(&link, band());
        assert!(matches!(got, TouchVerdict::Unread(_)), "two: {got:?}");
    }
}

/// **A sheet along the touch line itself refuses**: a whole plane square to
/// both walls, which crosses them along the line, and the cut itself refuses
/// it. Red where the walls are cut at a ray inside another sector.
fn a_sheet_through_the_line_refuses<T: Decide>() {
    for p in apexes::<T>() {
        let ([on], x) = (added(), v(1.0, 0.0, 0.0));
        let fan = TangentFan::Inside {
            reach: geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::one())),
            frame: [x, v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
        };
        let surface = plane(p, x, v(0.0, 1.0, 0.0));
        let sheet = FaceSector::tangent(surface, geom_brep::FaceSense::ALONG, x, p, fan, band())
            .expect("a whole plane")
            .on_surface(on);
        let mut pieces = stand(p, 0.0, true);
        pieces.push(sheet);
        assert_not_cut(p, pieces);
    }
}

/// **A third sheet on the touch line refuses**: the plate hollowed by a
/// three-sided pyramid with its tip at `p` and one edge along the line, so
/// that three sheets meet on it and the record names two. Everything about
/// the line is material, and the hollow stands clear of the floor. The cut
/// itself refuses. Red where the walls are cut at a ray another sector is
/// bounded by.
fn a_hollows_edge_on_the_line_refuses<T: Decide>() {
    for p in apexes::<T>() {
        let ([z, a, b], on) = (added::<EdgeKey, 3>(), added::<SurfaceKey, 3>());
        let up = v(0.0, 0.0, 1.0);
        let (left, right) = (v::<T>(-1.0, -1.0, 1.0), v::<T>(1.0, -1.0, 1.0));
        let mut pieces = stand(p, 0.0, true);
        for (k, (d, e)) in [
            ((right, a), (up, z)),
            ((up, z), (left, b)),
            ((left, b), (right, a)),
        ]
        .into_iter()
        .enumerate()
        {
            let m = d.0.cross(e.0).normalize();
            let ends = [edge(d.1, 0.0), edge(e.1, 0.0)];
            let side = plane(p, m, d.0.normalize());
            pieces.push(corner(p, side, (d.0, e.0), ends, on[k]));
        }
        assert_not_cut(p, pieces);
    }
}

/// **A groove's edge at the open end refuses**: the plate grooved along `x`,
/// the groove's edge through `p` bending up between the two walls. The
/// remainder reads the edge clear of the floor, and has no walls to read it
/// against. Red where a sheet that is a face of neither edge is passed at an
/// open end.
fn a_groove_across_the_open_end_refuses<T: Decide>() {
    let n = 1.25_f64.sqrt();
    let x = v(1.0, 0.0, 0.0);
    for p in apexes::<T>() {
        for y in [-1.0, 0.25] {
            let ([e], [low, high]) = (added(), added());
            let bent = || Bound {
                bend: v(0.0, y, 1.0),
                ..edge(e, 1.0)
            };
            let (l, h) = (v(0.0, 0.5 / n, 1.0 / n), v(0.0, -1.0 / n, -0.5 / n));
            let mut pieces = stand(p, 0.0, true);
            pieces.push(half(p, plane(p, l, x), (l, -x), bent(), low));
            pieces.push(half(p, plane(p, h, x), (h, x), bent(), high));
            let got = read(p, pieces, TOUCH);
            assert!(matches!(got, TouchVerdict::Unread(_)), "{y}: {got:?}");
        }
    }
}

/// **Two walls tangent from inside refuse**: a blade standing on the floor,
/// its two sides a plane and the wall of a bore, no thickness left between
/// them along the line. Red where a pair of sheets open at an end is read
/// with the material between them.
fn a_blade_with_no_thickness_on_the_line_refuses<T: Decide>() {
    for p in apexes::<T>() {
        let ([e, a], [side, floor, bore]) = (keys(), keys());
        let (x, y, z) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(p - y, z, y),
            radius: geom::Radius::fixture_at(1.0, Tol::witness()),
        };
        let fan = TangentFan::Edge {
            along: UnitVec3::squared(x),
            reach: geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::one())),
            edge: edge(a, -1.0),
            ends: None,
        };
        let inward = geom_brep::FaceSense::AGAINST;
        let pieces = vec![
            half(p, plane(p, y, x), (y, -x), edge(e, 0.0), side),
            half(p, plane(p, z, x), (z, x), edge(e, 0.0), floor),
            FaceSector::tangent(wall, inward, -y, p, fan, band())
                .expect("a half plane")
                .on_surface(bore),
            half(p, plane(p, z, x), (z, -x), edge(a, -1.0), floor),
        ];
        let got = read(p, pieces, TOUCH);
        assert!(matches!(got, TouchVerdict::Unread(_)), "{got:?}");
    }
}

/// **An open end no record names refuses**: half the plate and half the rod,
/// cut square at `x = 0` and joined there along an edge their walls share,
/// so that the walls are bounded along the line with nothing cut. Red where
/// a pair of any two faces is read open.
fn an_open_end_off_the_record_refuses<T: Decide>() {
    for p in apexes::<T>() {
        let ([line, e, a, f], [side, under, wall, end]) = (keys(), keys());
        let (x, y, z) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
        let rod = geom::Surface::Cylinder {
            frame: geom::Frame::new(p + y, z, -y),
            radius: geom::Radius::fixture_at(1.0, Tol::witness()),
        };
        let foot = || plane(p, -z, x);
        let [line, e, f] = [line, e, f].map(|k| edge(k, 0.0));
        let arc = edge(a, 1.0);
        let pieces = vec![
            corner(p, plane(p, y, x), (z, x), [line, e], side),
            corner(p, foot(), (x, -y), [e, f], under),
            corner(p, rod, (x, z), [arc, line], wall),
            corner(p, foot(), (y, x), [f, arc], under),
            half(p, plane(p, -x, y), (-x, -y), f, end),
        ];
        let got = read(p, pieces, None);
        assert!(matches!(got, TouchVerdict::Unread(_)), "{got:?}");
    }
}

/// **A touch line that ends inside one of its faces rests**, whichever face
/// the record names first, and refuses with no record. Red where a whole
/// plane is cut nowhere, or its two parts are not joined again.
fn an_end_inside_the_plates_face_rests<T: Decide>() {
    for p in hung_apexes::<T>() {
        for touch in [[0, 1], [1, 0]] {
            let got = read(p, hang(p, round(p)), Some(touch));
            assert!(rests(&got), "{touch:?}: {got:?}");
        }
        let got = read(p, hang(p, round(p)), None);
        assert!(matches!(got, TouchVerdict::Unread(_)), "no record: {got:?}");
    }
}

/// **Where a whole plane is parted behind the line changes no verdict**: 5°,
/// 20° and 40° either way of the opposite ray, over the rod that rests and
/// the wall that passes through the plate. Red where a verdict rests on that
/// ray.
fn the_ray_behind_the_line_changes_nothing<T: Decide>() {
    for p in hung_apexes::<T>() {
        for degrees in [0.0, 5.0, -5.0, 20.0, -20.0, 40.0, -40.0] {
            let got = read_parted(p, hang(p, round(p)), degrees);
            assert!(rests(&got), "{degrees}: {got:?}");
            let through = read_parted(p, hang(p, saddle(p)), degrees);
            assert_eq!(
                through,
                read(p, hang(p, saddle(p)), TOUCH_INSIDE),
                "{degrees}"
            );
        }
    }
}

/// The plate's side and the rod's wall, by their places in [`hang`].
const TOUCH_INSIDE: Option<[usize; 2]> = Some([0, 1]);

/// **A wall through the plate on one side of the line refuses**: a saddle
/// that stands off it on the other. The pair on that side does not read; were
/// it passed over, the plate and the wall would be left on each other there,
/// which refuses too.
fn a_wall_through_the_plate_on_one_side_refuses<T: Decide>() {
    for p in hung_apexes::<T>() {
        let got = read(p, hang(p, saddle(p)), TOUCH_INSIDE);
        let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
        assert_eq!(got, unread);
    }
}

/// **A sheet on the ray behind the line refuses**: the plate hollowed below
/// `p` by a pyramid with its tip there and an edge along `−z`. The hollow is
/// clear of the rod, and of the plate's side but along that edge. So with a
/// rod's wall or a bore's for the plate's side. Red where a
/// whole sheet is parted at a ray another sector holds.
fn a_hollows_edge_behind_the_line_refuses<T: Decide>() {
    let flat = |p| {
        let side = plane(p, v(0.0, 1.0, 0.0), v(1.0, 0.0, 0.0));
        (side, geom_brep::FaceSense::ALONG)
    };
    let walls: [&dyn Fn(Point3<T>) -> Wall<T>; 3] =
        [&flat, &|p| rod_wall(p, 2.0), &|p| bore_wall(p, 2.0)];
    for (p, wall) in hung_apexes::<T>()
        .into_iter()
        .flat_map(|p| walls.map(|wall| (p, wall)))
    {
        let ([z, a, b], on) = (added::<EdgeKey, 3>(), added::<SurfaceKey, 3>());
        let down = v(0.0, 0.0, -1.0);
        let (left, right) = (v::<T>(-1.0, -1.0, -1.0), v::<T>(1.0, -1.0, -1.0));
        let mut pieces = hang_on(p, wall(p), round(p));
        let sides = [
            ((down, z), (right, a)),
            ((left, b), (down, z)),
            ((right, a), (left, b)),
        ];
        for (k, (d, e)) in sides.into_iter().enumerate() {
            let m = d.0.cross(e.0).normalize();
            let ends = [edge(d.1, 0.0), edge(e.1, 0.0)];
            pieces.push(corner(
                p,
                plane(p, m, d.0.normalize()),
                (d.0, e.0),
                ends,
                on[k],
            ));
        }
        let got = read(p, pieces, TOUCH_INSIDE);
        assert!(matches!(got, TouchVerdict::Unread(_)), "{got:?}");
    }
}

/// The link of `pieces` cut along the line between the plate's side and the
/// rod's wall ([`hang`]).
fn cut_hung<T: Decide>(
    p: Point3<T>,
    pieces: Vec<TangentPiece<T>>,
) -> Result<Link<T, Dir<T>>, TouchUnread> {
    let faces: [FaceKey; 8] = keys();
    let touch = TouchRay {
        faces: [faces[0], faces[1]],
        along: Dir::to_far(p, p + v(0.0, 0.0, 1.0)).expect("a metre"),
    };
    let sectors = |s: &&TangentPiece<T>| matches!(s, TangentPiece::Sector(_));
    let named = faces[..pieces.iter().filter(sectors).count()].to_vec();
    Link::of_tangent(p, pieces)?.cut_at_touches(named, &[touch], band())
}

/// **A whole plane is cut behind the line only where that ray is clear**: a
/// half plane bounded along it, or a horn along it, refuses the cut itself,
/// and neither does off to the side. Red where the ray is not asked for, or
/// for a sector or a horn alone.
fn a_ray_behind_the_line_that_is_not_clear_refuses_the_cut<T: Decide>() {
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    for p in hung_apexes::<T>() {
        for (aside, clear) in [(0.0, false), (0.5, true)] {
            let along: Vec3<T> = v(aside, 0.0, -1.0).normalize();
            let ([e, a], [on]) = (added(), added());
            let m = along.cross(v(0.0, 1.0, 0.0)).normalize();
            let sheet = half(p, plane(p, m, along), (m, along), edge(e, 0.0), on);
            let horn = TangentPiece::Horn(Horn {
                outward: m,
                apex: p,
                ends: [edge(e, 0.0), edge(a, 1.0)].map(|b| (Dir::row(along), b)),
            });
            for (what, piece) in [("sheet", sheet), ("horn", horn)] {
                let mut pieces = hang(p, round(p));
                pieces.push(piece);
                match cut_hung(p, pieces) {
                    Ok(link) => assert!(clear && link.seamed(), "{what} {aside}"),
                    Err(why) => assert!(!clear && why == unread, "{what} {aside}: {why:?}"),
                }
            }
        }
    }
}

/// **Two halves that do not join behind the line refuse**: the rod that rests,
/// one half of the plate's side made the half of another cut. Red where a
/// verdict reads a link with that cut open.
fn halves_that_do_not_join_refuse<T: Decide>() {
    for p in hung_apexes::<T>() {
        let mut link = cut_hung(p, hang(p, round(p))).expect("cut");
        assert!(rests(&rest::one_material_tangent(&link, band())), "joined");
        let bound = (link.faces.iter_mut())
            .filter_map(|f| f.tangent.as_mut()?.bounds.as_mut())
            .flatten()
            .find(|b| matches!(b.edge, Along::Seam(_)))
            .expect("a half");
        bound.edge = Along::Seam(Seam { touch: 1, face: 0 });
        let got = rest::one_material_tangent(&link, band());
        assert!(matches!(got, TouchVerdict::Unread(_)), "{got:?}");
    }
}

/// **Two sheets are joined at a ray of their plane, whatever else that ray is
/// drawn onto** ([`rest::stitched`]): the two undersides of [`stand`] at
/// `+x`, after a face whose last edge is what `+x` makes when it is drawn onto
/// that face's plane. The two undersides come back one sheet, and the face as
/// it was. Red where a ray is read along a bound of a plane it does not lie
/// in, which takes the face for one of the two and joins nothing.
fn undersides_join_beside_a_face_in_the_rays_shadow<T: Decide>() {
    for p in apexes::<T>() {
        let (x, z) = (v::<T>(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
        let ([a, b], [slanted], [under]) = (keys(), added(), keys());
        // `last` is `x` less its part along `(2, 1, −1)`, the normal of the
        // plane it makes with `first`.
        let (first, last) = (v::<T>(1.0, -1.5, 0.5), v(1.0, -1.0, 1.0));
        let ends = [edge(a, 0.0), edge(b, 0.0)];
        let across = plane(p, first.cross(last).normalize(), first.normalize());
        let pieces = [
            corner(p, across, (first, last), ends, slanted),
            half(p, plane(p, -z, x), (-z, x), edge(a, 0.0), under),
            half(p, plane(p, -z, x), (-z, -x), edge(b, 0.0), under),
        ];
        let sectors = pieces.into_iter().map(|piece| match piece {
            TangentPiece::Sector(s) => s,
            _ => panic!("a sector"),
        });
        let got = rest::stitched(
            p,
            sectors.collect(),
            [Dir::row(x)].into_iter(),
            Reading::plain(band()),
        );
        let wedges: Vec<_> = got.iter().map(|s| s.wedges().len()).collect();
        assert_eq!(wedges, [1, 8], "the face, and two halves of four wedges");
    }
}

/// [`hung_apexes`] of the rows on a cylinder's whole sheet, the far one 5 m
/// off at an ε of 1e-12: at 50 m, turned, in `Interval` the link refuses
/// undecided.
fn walled_apexes<T: Real>() -> [Point3<T>; 2] {
    let [near, far] = hung_apexes::<T>();
    let nearer = (Tol::witness().eps() * 1e11).clamp(0.1, 1.0);
    [near, near + (far - near) * T::from_f64(nearer)]
}

/// **A touch line that ends inside a cylinder's face rests**: the rod against
/// another rod's wall, thinner and thicker, and in a bore, whichever face the
/// record names first and wherever the wall is parted behind the line. Off the
/// record it refuses. Red where a cylinder's face is not cut behind the line,
/// or a verdict rests on that ray.
fn an_end_inside_a_cylinders_face_rests<T: Decide>() {
    for p in walled_apexes::<T>() {
        for wall in [rod_wall(p, 0.5), rod_wall(p, 2.0), bore_wall(p, 2.0)] {
            let stand = || hang_on(p, wall.clone(), round(p));
            for touch in [[0, 1], [1, 0]] {
                let got = read(p, stand(), Some(touch));
                assert!(rests(&got), "{touch:?} at {p:?}, {wall:?}: {got:?}");
            }
            for degrees in [5.0, -5.0, 20.0, -20.0, 40.0, -40.0] {
                let got = read_parted(p, stand(), degrees);
                assert!(rests(&got), "{degrees}: {got:?}");
            }
            let got = read(p, stand(), None);
            assert!(matches!(got, TouchVerdict::Unread(_)), "no record: {got:?}");
        }
    }
}

/// **A wall the rod does not part from, or lies on the wrong side of,
/// refuses**, however the wall is parted behind the line: a bore narrower than
/// the rod, one of the rod's own radius, and one wider by 3 ε, whose wall
/// parts from the rod's by less than the band over the metre they are read at.
/// Red where the two walls' bends are not read against each other.
fn a_bore_that_does_not_clear_the_rod_refuses<T: Decide>() {
    let eps = Tol::witness().eps();
    for p in hung_apexes::<T>() {
        for r in [0.9, 1.0, 1.0 + 3.0 * eps] {
            for degrees in [0.0, 20.0] {
                let got = read_parted(p, hang_on(p, bore_wall(p, r), round(p)), degrees);
                assert!(matches!(got, TouchVerdict::Unread(_)), "{r}: {got:?}");
            }
        }
    }
}

/// **A line that ends inside both faces refuses the cut**: two walls that both
/// run on past the end of it. Each holds the ray the other would be parted at.
/// Red where the two are parted one after the other.
fn an_end_inside_both_faces_refuses_the_cut<T: Decide>() {
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    for p in hung_apexes::<T>() {
        let [other] = added();
        let y = v(0.0, 1.0, 0.0);
        let fan = TangentFan::Inside {
            reach: geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::one())),
            frame: [v(-1.0, 0.0, 0.0), -y, v(0.0, 0.0, 1.0)],
        };
        let facing = FaceSector::tangent(round(p), geom_brep::FaceSense::ALONG, -y, p, fan, band())
            .expect("a whole sheet")
            .on_surface(other);
        let mut pieces = hang_on(p, rod_wall(p, 2.0), round(p));
        pieces.truncate(1);
        pieces.push(facing);
        assert_eq!(cut_hung(p, pieces).map(|_| ()), Err(unread));
    }
}

/// **Only a plane and a cylinder are cut behind a line**: a face on a sphere,
/// a torus or a cone in the plate's place refuses the cut itself. Red where a
/// face is cut because it lies on one stored surface.
fn another_face_is_not_cut_behind_the_line<T: Decide>() {
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    for p in hung_apexes::<T>() {
        let (y, z) = (v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
        let ball = geom::Surface::Sphere {
            frame: geom::Frame::new(p - y, z, y),
            radius: geom::Radius::fixture_at(1.0, Tol::witness()),
        };
        for on in [ball, saddle(p)] {
            let sheet = (on, geom_brep::FaceSense::ALONG);
            let got = cut_hung(p, hang_on(p, sheet, round(p)));
            assert_eq!(got.map(|_| ()), Err(unread));
        }
    }
}

/// **A sheet cut behind the line and joined again is the sheet it was**: what
/// the two pairs leave of a bore's wall is the wall below the rod's rim, as it
/// stands where the rim bounds it and nothing was cut, its bounds, its plane
/// and its fan; and two halves with nothing taken from them, joined at both
/// their rays, are the whole sheet, which has no bound. Red where a joined
/// sheet keeps the cut's bound, or is not closed, or where halves of two cuts
/// are joined as one's.
fn a_sheet_joined_again_is_as_if_never_cut<T: Decide>() {
    for p in hung_apexes::<T>() {
        let (x, y) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0));
        let (wall, sense) = bore_wall(p, 2.0);
        let pieces = hang_on(p, (wall.clone(), sense), round(p));
        let sector = |piece| match piece {
            TangentPiece::Sector(s) => s,
            _ => panic!("a sector"),
        };
        let link = cut_hung(p, pieces).expect("cut");
        assert!(link.seamed(), "parted");
        let rd = Reading::tied(band(), link.cone.tie + link.cone.tie);
        let lenses = second_order::lenses(&link, rd).expect("two pairs");
        assert_eq!(lenses.len(), 2);
        let left = lenses.into_iter().filter_map(|w| w.rest).collect();
        let [joined] = &rest::rejoined(left)[..] else {
            panic!("one sheet");
        };
        let [rim] = keys();
        let fan = TangentFan::Edge {
            along: UnitVec3::squared(x),
            reach: geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::one())),
            edge: edge(rim, 1.0),
            ends: None,
        };
        let below = FaceSector::tangent(wall, sense, y, p, fan, band());
        let below = sector(below.expect("a half plane"));
        let bounds = |s: &FaceSector<T, Dir<T>>| {
            (s.face.tangent.and_then(|t| t.bounds)).map(|b| b.map(|b| (b.edge, b.line)))
        };
        assert_eq!(bounds(joined), bounds(&below));
        assert_eq!(joined.sector.closed, below.sector.closed);
        let ends = |s: &FaceSector<T, Dir<T>>| s.sector.bounds().expect("bounded");
        let plain = Reading::plain(band());
        for (a, b) in ends(joined).into_iter().zip(ends(&below)) {
            assert!(on_ray(p, y, a, b, plain.into()), "{a:?} is not {b:?}");
        }
        // Nothing taken: the touch's two bounds made one cut's as well.
        let whole = || sector(hang_on(p, bore_wall(p, 2.0), round(p)).swap_remove(0));
        let halves = whole()
            .cut_whole_at(
                Dir::to_far(p, p + v(0.0, 0.0, 1.0)).expect("a metre"),
                Dir::row(v(0.0, 0.0, -1.0)),
                Bound::seam(Seam { touch: 1, face: 1 }, Vec3::zero()),
                Seam { touch: 0, face: 0 },
            )
            .expect("cut");
        let [joined] = &rest::rejoined(halves.into())[..] else {
            panic!("one sheet");
        };
        assert!(joined.sector.closed && whole().sector.closed);
        assert!(bounds(joined).is_none() && bounds(&whole()).is_none());
    }
}

/// **The cut behind a line bends as the sheet it is on does**, wherever it is
/// put: along a cylinder of radius 2, `θ` off its ruling, by `sin²θ / 2`
/// toward its axis; along a plane by nothing. Red where a cut off the ruling is
/// taken for a straight one.
fn the_cut_behind_a_line_bends_as_the_sheet_does() {
    for p in apexes::<f64>() {
        let (y, z) = (v::<f64>(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
        let flat = (plane(p, y, v(1.0, 0.0, 0.0)), geom_brep::FaceSense::ALONG);
        for ((on, sense), toward) in [
            (flat, 0.0),
            (rod_wall(p, 2.0), -0.5),
            (bore_wall(p, 2.0), 0.5),
        ] {
            for degrees in [0.0_f64, 5.0, -40.0] {
                let TangentPiece::Sector(whole) =
                    hang_on(p, (on.clone(), sense), round(p)).swap_remove(0)
                else {
                    panic!("a sector");
                };
                let (sin, cos) = degrees.to_radians().sin_cos();
                let seam = Seam { touch: 0, face: 0 };
                let halves = whole
                    .cut_whole_at(
                        Dir::to_far(p, p + z).expect("a metre"),
                        Dir::row(v(sin, 0.0, -cos)),
                        Bound::touch(0),
                        seam,
                    )
                    .expect("cut");
                let bounds = halves.map(|h| h.face.tangent.and_then(|t| t.bounds));
                let [Some([_, last]), Some([first, _])] = bounds else {
                    panic!("bounded");
                };
                for bound in [last, first] {
                    assert_eq!((bound.edge, bound.line), (Along::Seam(seam), false));
                    let off = (bound.bend - v(0.0, toward * sin * sin, 0.0)).norm();
                    assert!(off < 1e-12, "{degrees}: {bound:?}");
                }
            }
        }
    }
}

/// **Two parts of one cylinder's sheet are not joined at an open end's ray**
/// ([`rest::stitched`]), where two parts of one plane are: nothing there says
/// that the two are one face. Red where the join at an open end is taken off
/// a cylinder.
fn a_cylinders_parts_are_not_joined_at_an_open_end<T: Decide>() {
    for p in apexes::<T>() {
        let ([a, b], [on]) = (keys(), keys());
        let (x, y) = (v::<T>(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0));
        let (wall, _) = rod_wall(p, 2.0);
        for (surface, left) in [(plane(p, y, x), 1), (wall, 2)] {
            let parts = [(x, a), (-x, b)]
                .map(|(along, e)| half(p, surface.clone(), (y, along), edge(e, 0.0), on));
            let sectors = parts.into_iter().map(|piece| match piece {
                TangentPiece::Sector(s) => s,
                _ => panic!("a sector"),
            });
            let open = [Dir::row(x)].into_iter();
            let got = rest::stitched(p, sectors.collect(), open, Reading::plain(band()));
            assert_eq!(got.len(), left);
        }
    }
}

#[test]
fn the_cut_behind_a_line_bends_as_its_sheet() {
    both_ways(the_cut_behind_a_line_bends_as_the_sheet_does);
}

macro_rules! at_both {
    ($($name:ident)*) => {
        mod at_f64 {
            $(#[test] fn $name() { super::both_ways(super::$name::<f64>); })*
        }
        mod at_interval {
            $(#[test] fn $name() { super::both_ways(super::$name::<geom_core::Interval>); })*
        }
    };
}
at_both! {
    a_recorded_end_on_the_floor_rests
    undersides_on_two_surfaces_refuse
    an_edge_across_the_open_end_refuses
    two_touch_lines_at_one_point_are_not_one
    a_sheet_through_the_line_refuses
    a_hollows_edge_on_the_line_refuses
    a_groove_across_the_open_end_refuses
    a_blade_with_no_thickness_on_the_line_refuses
    an_open_end_off_the_record_refuses
    an_end_inside_the_plates_face_rests
    the_ray_behind_the_line_changes_nothing
    a_wall_through_the_plate_on_one_side_refuses
    a_hollows_edge_behind_the_line_refuses
    a_ray_behind_the_line_that_is_not_clear_refuses_the_cut
    halves_that_do_not_join_refuse
    undersides_join_beside_a_face_in_the_rays_shadow
    an_end_inside_a_cylinders_face_rests
    a_bore_that_does_not_clear_the_rod_refuses
    an_end_inside_both_faces_refuses_the_cut
    another_face_is_not_cut_behind_the_line
    a_sheet_joined_again_is_as_if_never_cut
    a_cylinders_parts_are_not_joined_at_an_open_end
}
