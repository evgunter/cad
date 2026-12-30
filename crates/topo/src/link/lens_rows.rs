//! **Two sheets on one wedge, read one order down**
//! ([`second_order::lenses`], [`rest::one_material`]): a rod and a bore
//! of one radius whose axes cross, tangent at `p` along `x = 1` (about
//! `p`), each face's corner there bounded by the two curves the
//! carriers meet in. Their sheets part between those curves: a void
//! where each stands on the other's outward side, a sliver of material
//! where each stands behind the other. Each row near the origin and a
//! kilometre off it, in `f64` and in `Interval`, its directions in the
//! frame [`v`] turns.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom_core::{Interval, Tol};
use test_utils::fuzz;

use super::*;

mod gap;

/// A tangent plane's reach stated exactly, for a row.
fn ex<T: Decide>(l: f64) -> geom_brep::LeverBounds<T> {
    geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::from_f64(l)))
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance is a band")
}

/// `(x, y, z)` in the rows' frame, turned a third of a turn about
/// `(1, 1, 1)` to `(z, x, y)`: the whole plane square to a lens's middle
/// then spans the apex's `y` and `z`. Spanning its `x` and `y` (a
/// kilometre and two off), its own rays read against its own wedges on
/// `Interval` at the finest band in band, before any lens is read (as
/// `second_order_rows::turned` finds).
fn v<T: Real>(x: f64, y: f64, z: f64) -> Vec3<T> {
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

/// The cylinder of radius `r` and unit axis `axis` through `p`, its axis
/// `r` behind `p` along `x`.
fn cylinder<T: Real>(p: Point3<T>, axis: Vec3<T>, r: f64) -> geom::Surface<T> {
    cylinder_behind(p, r, v(1.0, 0.0, 0.0), axis)
}

/// The cylinder of radius `r` and unit axis `axis` through `p`, its axis
/// `r` behind `p` along the unit `out`, square to `axis`.
fn cylinder_behind<T: Real>(p: Point3<T>, r: f64, out: Vec3<T>, axis: Vec3<T>) -> geom::Surface<T> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(p - out * T::from_f64(r), axis, out),
        radius: geom::Radius::fixture_at(r, geom_core::Tol::witness()),
    }
}

/// A face on `surface` of `Face::sense` `sense` cornered at `p`, of
/// outward unit `m`, from `d0` round to `d1` along the edges `ends`, each
/// bending as a curve on both carriers does.
fn corner<T: Decide>(
    p: Point3<T>,
    (surface, sense): (geom::Surface<T>, bool),
    m: Vec3<T>,
    (d0, d1): (Vec3<T>, Vec3<T>),
    ends: [EdgeKey; 2],
) -> TangentPiece<T> {
    let bend = |edge| Bound {
        edge,
        line: false,
        circle: false,
        bend: Some(v(-0.5, 0.0, 0.0)),
    };
    let fan = TangentFan::Corner {
        d0: Dir::row(d0),
        d1: Dir::row(d1),
        bounds: ends.map(bend),
        spur: false,
    };
    FaceSector::tangent(
        surface,
        geom_brep::FaceSense::of_same_sense(sense),
        m,
        p,
        fan,
        band(),
    )
    .expect("a corner's piece")
}

/// The two faces of one lens about `p`, on the wedge from `d0` round
/// `+x` to `d1`: the first on `first`, outward `+x`, the second on
/// `second`, outward `−x` leaning `lean` (a sine) toward `−z`, the two
/// bounded by the same two edges `k`.
fn leaning<T: Decide>(
    p: Point3<T>,
    (first, second): (geom::Surface<T>, geom::Surface<T>),
    (d0, d1): (Vec3<T>, Vec3<T>),
    k: [EdgeKey; 2],
    lean: f64,
) -> [TangentPiece<T>; 2] {
    let back = v::<T>(-(1.0 - lean * lean).sqrt(), 0.0, -lean);
    [
        corner(p, (first, true), v(1.0, 0.0, 0.0), (d0, d1), [k[0], k[1]]),
        corner(p, (second, false), back, (d1, d0), [k[1], k[0]]),
    ]
}

/// [`leaning`] with no lean.
fn lens<T: Decide>(
    p: Point3<T>,
    sheets: (geom::Surface<T>, geom::Surface<T>),
    wedge: (Vec3<T>, Vec3<T>),
    k: [EdgeKey; 2],
) -> [TangentPiece<T>; 2] {
    leaning(p, sheets, wedge, k, 0.0)
}

/// The rod along `y` of radius 1 and the bore along `z` of radius
/// `wide`, through `p`.
fn rod_and_bore<T: Real>(p: Point3<T>, wide: f64) -> (geom::Surface<T>, geom::Surface<T>) {
    rod_and_bore_of(p, 1.0, wide)
}

/// The rod along `y` of radius `rod` and the bore along `z` of radius
/// `bore`, through `p`.
fn rod_and_bore_of<T: Real>(
    p: Point3<T>,
    rod: f64,
    bore: f64,
) -> (geom::Surface<T>, geom::Surface<T>) {
    (
        cylinder(p, v(0.0, 1.0, 0.0), rod),
        cylinder(p, v(0.0, 0.0, 1.0), bore),
    )
}

/// The quarter about `±z` (`up`) or `±y` of the plane `x = 0` about `p`,
/// its two bounds the diagonals.
fn quarter<T: Real>(about: [f64; 3]) -> (Vec3<T>, Vec3<T>) {
    let [x, y, z] = about;
    // Round `+x` from `about`'s clockwise diagonal to its counterclockwise
    // one: `x̂ × about` is a quarter turn on.
    let side = [0.0, -z, y];
    (
        v::<T>(x + -side[0], y - side[1], z - side[2]),
        v::<T>(x + side[0], y + side[1], z + side[2]),
    )
}

/// A whole plane through `p` of outward unit `m`.
fn whole<T: Decide>(p: Point3<T>, m: Vec3<T>) -> TangentPiece<T> {
    whole_on(p, plane(p, m), m)
}

/// The whole tangent plane at `p`, of outward unit `m`, of a face on
/// `surface` holding `p` inside it.
fn whole_on<T: Decide>(p: Point3<T>, surface: geom::Surface<T>, m: Vec3<T>) -> TangentPiece<T> {
    let fan = TangentFan::Inside {
        reach: ex(2.0),
        frame: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
    };
    FaceSector::tangent(surface, geom_brep::FaceSense::ALONG, m, p, fan, band())
        .expect("a whole tangent plane")
}

fn read<T: Decide>(p: Point3<T>, pieces: Vec<TangentPiece<T>>) -> TouchVerdict {
    rest::one_material_tangent(&Link::of_tangent(p, pieces).expect("a link"), band())
}

/// **A lens is the void or the sliver its sheets bend to.** Where the
/// rod is outward `+x` and the bore `−x` (the rod and the bore's
/// complement joined, `rod ∪ bore`), the two sheets on the quarter
/// about `±z` part with each on the other's outward side: two voids in
/// the material. On the quarters about `±y` (`rod ∩ bore`) each stands
/// behind the other: two slivers of material, as on the quarter about
/// `z` with the bore outward `+x` and the rod `−x`. Either alone
/// at the point is a rest. Read against a whole plane through `p`
/// square to the lens's middle, the lens must be the region's other
/// kind: a void inside the plane's material and a sliver outside it rest,
/// the other two are refused. One tangent plane cut in two along the
/// same two edges, both faces the same way out, is no lens. A
/// plane through the lens's middle crosses it. Red where a lens's kind
/// is read the other way round, the region round it is not read, a pair
/// facing one way is taken for a lens, or a sheet crossing it is passed.
fn a_lens_is_the_void_or_the_sliver_its_sheets_bend_to<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    for (at, p) in apexes::<T>().into_iter().enumerate() {
        let k = edges(4);
        let pair = |i: usize| [k[i], k[i + 1]];
        let mut joined = Vec::new();
        for (up, i) in [(1.0, 0), (-1.0, 2)] {
            joined.extend(lens(
                p,
                rod_and_bore(p, 1.0),
                quarter([0.0, 0.0, up]),
                pair(i),
            ));
        }
        let got = read(p, joined);
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "rod ∪ bore: two voids at {p:?}: {got:?}"
        );
        let mut met = Vec::new();
        for (up, i) in [(1.0, 0), (-1.0, 2)] {
            met.extend(lens(
                p,
                rod_and_bore(p, 1.0),
                quarter([0.0, up, 0.0]),
                pair(i),
            ));
        }
        let got = read(p, met);
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "rod ∩ bore: two slivers at {p:?}: {got:?}"
        );
        // A void about +z and a sliver about −z: no one material outside
        // them.
        let mut mixed = Vec::new();
        mixed.extend(lens(
            p,
            rod_and_bore(p, 1.0),
            quarter([0.0, 0.0, 1.0]),
            pair(0),
        ));
        let (rod, bore) = rod_and_bore(p, 1.0);
        mixed.extend(lens(p, (bore, rod), quarter([0.0, 0.0, -1.0]), pair(2)));
        assert_eq!(read(p, mixed), unread, "a void and a sliver at {p:?}");
        // The rod's tangent plane cut in two along the lens's edges, the
        // two faces the same way out: one sheet, no lens, read as one flat
        // link, which ties no winding (in band).
        let (d0, d1) = quarter::<T>([0.0, 0.0, 1.0]);
        let rod = || rod_and_bore(p, 1.0).0;
        let halves = vec![
            corner(p, (rod(), true), v(1.0, 0.0, 0.0), (d0, d1), pair(0)),
            corner(p, (rod(), true), v(1.0, 0.0, 0.0), (d1, d0), [k[1], k[0]]),
        ];
        assert_eq!(
            read(p, halves),
            TouchVerdict::Unread(TouchUnread::InBand),
            "a tangent plane in two at {p:?}"
        );
        // The plane y = 0 through the lens's middle crosses both its
        // sheets. It holds the middle, so it spans the apex's `x`: a
        // kilometre off, on `Interval` at the finest band, its own rays
        // read in band (as [`v`] says), and it refuses there.
        let mut crossed: Vec<_> =
            lens(p, rod_and_bore(p, 1.0), quarter([0.0, 0.0, 1.0]), pair(0)).into();
        crossed.push(whole(p, v(0.0, 1.0, 0.0)));
        let got = read(p, crossed);
        let far = at == 1;
        assert!(
            got == TouchVerdict::Crossing
                || (far && got == TouchVerdict::Unread(TouchUnread::InBand)),
            "a plane through a lens at {p:?}: {got:?}"
        );
        // One lens about +z against the plane z = 0 about p.
        for (what, void, below, rests) in [
            ("a void in the plane's material", true, false, true),
            ("a void outside it", true, true, false),
            ("a sliver outside it", false, true, true),
            ("a sliver in its material", false, false, false),
        ] {
            let (rod, bore) = rod_and_bore(p, 1.0);
            let sheets = if void { (rod, bore) } else { (bore, rod) };
            let mut pieces: Vec<_> = lens(p, sheets, quarter([0.0, 0.0, 1.0]), pair(0)).into();
            pieces.push(whole(p, v(0.0, 0.0, if below { 1.0 } else { -1.0 })));
            let got = read(p, pieces);
            if rests {
                assert!(
                    matches!(got, TouchVerdict::Rest(_)),
                    "{what} at {p:?}: {got:?}"
                );
            } else {
                assert_eq!(got, unread, "{what} at {p:?}");
            }
        }
    }
}

#[test]
fn a_lens_is_the_void_or_the_sliver_its_sheets_bend_to_f64() {
    a_lens_is_the_void_or_the_sliver_its_sheets_bend_to::<f64>();
}

#[test]
fn a_lens_is_the_void_or_the_sliver_its_sheets_bend_to_interval() {
    a_lens_is_the_void_or_the_sliver_its_sheets_bend_to::<Interval>();
}

/// **A lens the bends do not decide is not read**: sheets that do not
/// meet along their bounds one order down (a bore of radius 2, which
/// holds neither curve); a bore turned off the rod's axis by so little
/// that the sheets part across the wedge by less than the band at its
/// arm; a curve both faces hold along one bound only, and a bound 2°
/// off the curve's tangent (each bound is read); a rod flush in a wider
/// bore along their common ruling, two
/// sheets on one half-plane that share no two edges; and a void
/// just past the escalation whose second plane leans off the first by
/// nine tenths of the band's zero at the arm, which rests unleaning. Red
/// where a lens is read without its bounds, a parting in band is taken
/// for a side, sheets merely on each other are refused as planes on
/// each other, or the lean is not charged.
fn a_lens_the_bends_do_not_decide_is_not_read<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    let zero = band().zero();
    for p in apexes::<T>() {
        let k = edges(4);
        let pair = |i: usize| [k[i], k[i + 1]];
        let mut closed: Vec<_> =
            lens(p, rod_and_bore(p, 2.0), quarter([0.0, 0.0, 1.0]), pair(0)).into();
        closed.extend(lens(
            p,
            rod_and_bore(p, 2.0),
            quarter([0.0, 0.0, -1.0]),
            pair(2),
        ));
        assert_eq!(read(p, closed), unread, "a bore of radius 2 at {p:?}");
        // Axes `ε` apart part the sheets by about `ε·l²` at the middle:
        // here a tenth of the band's zero at the arm.
        let tilt = 0.1 * zero;
        let near_rod = |up: f64, keys| {
            let (rod, _) = rod_and_bore(p, 1.0);
            let twin = geom::Surface::Cylinder {
                frame: geom::Frame::new(
                    p - v::<T>(1.0, 0.0, 0.0),
                    v(0.0, tilt.cos(), tilt.sin()),
                    v(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture_at(1.0, geom_core::Tol::witness()),
            };
            let (d0, d1) = quarter::<T>([0.0, 0.0, up]);
            lens(p, (rod, twin), (d0, d1), keys)
        };
        let mut twins: Vec<_> = near_rod(1.0, pair(0)).into();
        twins.extend(near_rod(-1.0, pair(2)));
        assert_eq!(
            read(p, twins),
            unread,
            "a bore off the rod's axis by {tilt} at {p:?}"
        );
        // A rod in a bore of radius 2 along their common ruling, `p`
        // inside it: two sheets on one half-plane, tied along one line
        // edge each, which the first order keeps. No lens: they meet only
        // to first order, unread, not refused as faces on each other.
        let own = edges(2);
        let along = |surface, sense, m: Vec3<T>, dir: f64, edge| {
            let fan = TangentFan::Edge {
                on: Dir::at(UnitVec3::along(v(0.0, dir, 0.0)), ex(2.0)),
                edge: Bound {
                    edge,
                    line: true,
                    circle: false,
                    bend: Some(Vec3::zero()),
                },
                ends: None,
            };
            FaceSector::tangent(surface, sense, m, p, fan, band()).expect("an edge's face")
        };
        let flush = vec![
            along(
                cylinder(p, v(0.0, 1.0, 0.0), 1.0),
                geom_brep::FaceSense::ALONG,
                v(1.0, 0.0, 0.0),
                1.0,
                own[0],
            ),
            along(
                cylinder(p, v(0.0, 1.0, 0.0), 2.0),
                geom_brep::FaceSense::AGAINST,
                v(-1.0, 0.0, 0.0),
                -1.0,
                own[1],
            ),
        ];
        assert_eq!(read(p, flush), unread, "a rod flush in a bore at {p:?}");
        // One bound's sheets meet one order down and the other's do not:
        // a cylinder of radius `1 + sin 2ψ` turned `ψ = 60°` off the bore's
        // axis toward `−y` holds the rod's curve along `u₀` alone; and the
        // rod and the bore on a wedge whose second ray is turned 2° off
        // their curve's tangent. Each refuses on that bound.
        let psi = 60f64.to_radians();
        let turned = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                p - v::<T>(1.0 + (2.0 * psi).sin(), 0.0, 0.0),
                v(0.0, -psi.sin(), psi.cos()),
                v(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture_at(1.0 + (2.0 * psi).sin(), geom_core::Tol::witness()),
        };
        let one: Vec<_> = lens(
            p,
            (rod_and_bore(p, 1.0).0, turned),
            quarter([0.0, 0.0, 1.0]),
            pair(0),
        )
        .into();
        assert_eq!(
            read(p, one),
            unread,
            "a curve held along one bound only at {p:?}"
        );
        let off = 137f64.to_radians();
        let (d0, _) = quarter::<T>([0.0, 0.0, 1.0]);
        let d1 = v::<T>(0.0, 2.0 * off.cos(), 2.0 * off.sin());
        let skew: Vec<_> = lens(p, rod_and_bore(p, 1.0), (d0, d1), pair(0)).into();
        assert_eq!(
            read(p, skew),
            unread,
            "a bound 2° off its curve's tangent at {p:?}"
        );
        // A void just past the escalation at the arm `√2` (`l²/2 = 1`,
        // each radius `1/q`), its second plane leaning off the first by
        // nine tenths of the zero there: the lean is charged.
        let q = band().escalate() + 0.5 * zero;
        let lean = 0.9 * zero / core::f64::consts::SQRT_2;
        let thin = |lean: f64| {
            let mut out: Vec<_> = leaning(
                p,
                rod_and_bore_of(p, 1.0 / q, 1.0 / q),
                quarter([0.0, 0.0, 1.0]),
                pair(0),
                lean,
            )
            .into();
            out.extend(lens(
                p,
                rod_and_bore_of(p, 1.0 / q, 1.0 / q),
                quarter([0.0, 0.0, -1.0]),
                pair(2),
            ));
            out
        };
        let got = read(p, thin(0.0));
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "a void just past the escalation at {p:?}: {got:?}"
        );
        assert_eq!(
            read(p, thin(lean)),
            TouchVerdict::Unread(TouchUnread::InBand),
            "the void with its second plane leaning at {p:?}"
        );
    }
}

#[test]
fn a_lens_the_bends_do_not_decide_is_not_read_f64() {
    a_lens_the_bends_do_not_decide_is_not_read::<f64>();
}

#[test]
fn a_lens_the_bends_do_not_decide_is_not_read_interval() {
    a_lens_the_bends_do_not_decide_is_not_read::<Interval>();
}

/// A lens whose two edges' directions are read `off` theirs and known within
/// an `error` of an angle over a metre, as two faces tangent at `p` give a
/// spline edge's (`census::ground`), or, with a `lean`, as two that cross do:
/// `off` holds each edge's turn in the sheets' plane, and what it stands off
/// that plane by, as angles.
#[derive(Clone, Copy, Debug)]
struct Fitted {
    off: [[f64; 2]; 2],
    error: f64,
    lean: Option<f64>,
    /// Whether the edges' rays name their edges, as the census's do.
    named: bool,
}

/// [`lens`], its edges [`Fitted`].
fn fitted<T: Decide>(
    p: Point3<T>,
    (first, second): (geom::Surface<T>, geom::Surface<T>),
    (d0, d1): (Vec3<T>, Vec3<T>),
    k: [EdgeKey; 2],
    how: Fitted,
) -> Result<[TangentPiece<T>; 2], TouchUnread> {
    let x = v::<T>(1.0, 0.0, 0.0);
    let ray = |m: Vec3<T>, i: usize| {
        let d = [d0, d1][i];
        let [turn, rise] = how.off[i].map(|a| T::from_f64(a) * d.norm());
        let read = d + x.cross(d).normalize() * turn + x * rise;
        let turn = T::from_f64(how.error);
        let error = match how.lean.map(T::from_f64) {
            Some(lean) => DirError::Across { turn, lean },
            None => DirError::Within {
                area: T::zero(),
                length: turn,
            },
        };
        let ray = Dir::row(read).erring(Some(error)).held_to(m);
        let on = EdgeWay {
            edge: k[i],
            way: Way::Out,
        };
        let ray = if how.named { ray.on_edge(on) } else { ray };
        (ray, k[i])
    };
    let face = |surface, sense, m: Vec3<T>, ends: [usize; 2]| {
        let [(a, ka), (b, kb)] = ends.map(|i| ray(m, i));
        let spline = |edge| Bound {
            edge,
            line: false,
            circle: false,
            bend: None,
        };
        let fan = TangentFan::Corner {
            d0: a,
            d1: b,
            bounds: [spline(ka), spline(kb)],
            spur: false,
        };
        let sense = geom_brep::FaceSense::of_same_sense(sense);
        FaceSector::tangent(surface, sense, m, p, fan, band())
    };
    Ok([
        face(first, true, x, [0, 1])?,
        face(second, false, -x, [1, 0])?,
    ])
}

/// **A lens between spline edges is read as one between their curves**,
/// whatever each edge's direction reads within its error. The rod and the
/// bore of [`a_lens_is_the_void_or_the_sliver_its_sheets_bend_to`], every
/// edge read off its own, each of the sixteen ways: two voids, two slivers, a
/// void in a plane's material and a sliver outside it rest. A void beside a
/// sliver, a void outside the plane's material, a sliver in it and a plane
/// through the lens do not. The errors run from under the band to a
/// thousandth, so the four that rest do so well past where the reading of an
/// edge against its own face would be in band or outside.
///
/// Red where an edge is read off its face, where a pinch is read by the
/// direction its edge is read in, and where a direction's error is charged
/// against its own face's plane.
fn a_lens_between_fitted_edges_is_read_as_one_between_its_curves<T: Decide>() {
    // On `Interval`, a kilometre off, the rows' own rays are in band.
    let p = apexes::<T>()[0];
    let k = edges(4);
    let pair = |i: usize| [k[i], k[i + 1]];
    for error in [1e-10, 1e-8, 4.4e-6, 1e-3] {
        for ways in 0..16_u32 {
            let sign = |i: usize| if ways >> i & 1 == 0 { 1.0 } else { -1.0 };
            let e = 0.4 * error;
            let how = |i: usize| Fitted {
                off: [
                    [sign(i) * e, sign(i + 1) * e],
                    [sign(i + 1) * e, -sign(i) * e],
                ],
                error,
                lean: None,
                named: true,
            };
            let on = |about: [f64; 3], i: usize, turned: bool| {
                let (rod, bore) = rod_and_bore(p, 1.0);
                let sheets = if turned { (bore, rod) } else { (rod, bore) };
                fitted(p, sheets, quarter(about), pair(i), how(i)).expect("a lens's pieces")
            };
            let two = |a: [TangentPiece<T>; 2], b: [TangentPiece<T>; 2]| {
                read(p, a.into_iter().chain(b).collect())
            };
            let against = |a: [TangentPiece<T>; 2], m: Vec3<T>| {
                read(p, a.into_iter().chain([whole(p, m)]).collect())
            };
            let up = [0.0, 0.0, 1.0];
            let down = [0.0, 0.0, -1.0];
            let (z, y) = (v::<T>(0.0, 0.0, 1.0), v::<T>(0.0, 1.0, 0.0));
            for (what, got) in [
                ("two voids", two(on(up, 0, false), on(down, 2, false))),
                (
                    "two slivers",
                    two(
                        on([0.0, 1.0, 0.0], 0, false),
                        on([0.0, -1.0, 0.0], 2, false),
                    ),
                ),
                ("a void in material", against(on(up, 0, false), -z)),
                ("a sliver outside it", against(on(up, 0, true), z)),
            ] {
                assert!(
                    matches!(got, TouchVerdict::Rest(_)),
                    "{what}, {error:e}, {ways:04b}: {got:?}"
                );
            }
            for (what, got) in [
                (
                    "a void beside a sliver",
                    two(on(up, 0, false), on(down, 2, true)),
                ),
                ("a void outside material", against(on(up, 0, false), z)),
                ("a sliver in it", against(on(up, 0, true), -z)),
                ("a plane through a void", against(on(up, 0, false), y)),
                ("a plane through a sliver", against(on(up, 0, true), y)),
            ] {
                assert!(
                    !matches!(got, TouchVerdict::Rest(_)),
                    "{what}, {error:e}, {ways:04b}: {got:?}"
                );
            }
        }
    }
}

#[test]
fn a_lens_between_fitted_edges_is_read_as_one_between_its_curves_f64() {
    a_lens_between_fitted_edges_is_read_as_one_between_its_curves::<f64>();
}

#[test]
fn a_lens_between_fitted_edges_is_read_as_one_between_its_curves_interval() {
    a_lens_between_fitted_edges_is_read_as_one_between_its_curves::<Interval>();
}

/// **An error as wide as the lens leaves it undecided**, as do edges whose
/// rays name none: two voids that rest where each edge is its faces' and
/// known within a thousandth. So does a gap that the two sheets' planes could
/// make, each leaning within the band off the one it has on its edges, and one
/// that a tenth of a radian of either edge could: the flattest pair of voids
/// that reads.
#[test]
fn a_lens_its_edges_errors_could_change_is_undecided() {
    let p = Point3::<f64>::origin();
    let k = edges(4);
    let read_of = |radius: f64, error: f64, lean: Option<f64>, named: bool| {
        let how = Fitted {
            off: [[0.0; 2]; 2],
            error,
            lean,
            named,
        };
        let one = |up: f64, i: usize| {
            let wedge = quarter([0.0, 0.0, up]);
            fitted(
                p,
                rod_and_bore_of(p, radius, radius),
                wedge,
                [k[i], k[i + 1]],
                how,
            )
        };
        match (one(1.0, 0), one(-1.0, 2)) {
            (Ok(a), Ok(b)) => read(p, a.into_iter().chain(b).collect()),
            (Err(why), _) | (_, Err(why)) => TouchVerdict::Unread(why),
        }
    };
    let voids = |error, named| read_of(1.0, error, None, named);
    let got = voids(1e-3, true);
    assert!(matches!(got, TouchVerdict::Rest(_)), "{got:?}");
    for (error, named) in [(1.0, true), (0.3, true), (1e-3, false)] {
        let got = voids(error, named);
        assert!(
            matches!(got, TouchVerdict::Unread(_)),
            "{error}, named {named}: {got:?}"
        );
    }
    let eps = geom_core::Tol::witness().eps();
    let leaning = |radius, lean| read_of(radius, 0.01 * eps, Some(lean), true);
    let turned = |radius, turn| read_of(radius, turn, None, true);
    let rests = |got: &TouchVerdict| matches!(got, TouchVerdict::Rest(_));
    let flattest = (0..400)
        .map(|i| 10.0 / eps * 0.9_f64.powi(i))
        .find(|&radius| rests(&leaning(radius, 0.0)) && rests(&turned(radius, 1e-6)))
        .expect("a pair of voids that reads");
    for (what, flat, bent) in [
        (
            "planes that lean",
            leaning(flattest, 0.3 * eps),
            leaning(0.1 * flattest, 0.3 * eps),
        ),
        (
            "edges a tenth off",
            turned(flattest, 0.1),
            turned(0.1 * flattest, 0.1),
        ),
    ] {
        assert!(matches!(flat, TouchVerdict::Unread(_)), "{what}: {flat:?}");
        assert!(rests(&bent), "{what}, ten times as bent: {bent:?}");
    }
    // The pinch of two sheets that cross at an angle elsewhere is a zero, and
    // is read as one only where the edges' errors leave it one.
    let pinched = |turn: f64| read_of(1.0, turn, Some(0.0), true);
    assert!(rests(&pinched(0.01 * eps)));
    let got = pinched(5.0 * eps);
    assert!(matches!(got, TouchVerdict::Unread(_)), "{got:?}");
}

/// A planar face cornered at `p`, of outward unit `m`, from `d0` round
/// to `d1` along the line edges `ends`.
fn flat<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    (d0, d1): (Vec3<T>, Vec3<T>),
    ends: [EdgeKey; 2],
) -> TangentPiece<T> {
    let surface = geom::Surface::Plane {
        frame: geom::Frame::new(p, m, m.cross(v::<T>(1.0, 0.3, 0.7)).normalize()),
    };
    let line = |edge| Bound {
        edge,
        line: true,
        circle: false,
        bend: Some(Vec3::zero()),
    };
    let fan = TangentFan::Corner {
        d0: Dir::row(d0),
        d1: Dir::row(d1),
        bounds: ends.map(line),
        spur: false,
    };
    FaceSector::tangent(surface, geom_brep::FaceSense::ALONG, m, p, fan, band())
        .expect("a planar corner")
}

/// A box corner at `p` whose edge `a` runs along `(0, 0.3, 1)`, on the
/// lens plane `x = 0` strictly inside the quarter about `+z`, and whose
/// other two edges leave that plane toward `+x`: three planar corners, the corner a
/// hole (`hole`, each outward normal into it) or solid.
fn box_corner<T: Decide>(p: Point3<T>, hole: bool, k: [EdgeKey; 3]) -> Vec<TangentPiece<T>> {
    let unit = |[x, y, z]: [f64; 3]| {
        let n = (x * x + y * y + z * z).sqrt();
        [x / n, y / n, z / n]
    };
    let cross =
        |[a, b, c]: [f64; 3], [x, y, z]: [f64; 3]| [b * z - c * y, c * x - a * z, a * y - b * x];
    let dot = |[a, b, c]: [f64; 3], [x, y, z]: [f64; 3]| a * x + b * y + c * z;
    let a = unit([0.0, 0.3, 1.0]);
    let w = unit(cross(a, [1.0, 0.0, 0.0]));
    let off = |t: f64| unit([1.0, t * w[1], t * w[2]]);
    let (mut b, mut c) = (off(0.6), off(-0.6));
    if dot(cross(a, b), c) < 0.0 {
        std::mem::swap(&mut b, &mut c);
    }
    let vec = |[x, y, z]: [f64; 3]| v::<T>(2.0 * x, 2.0 * y, 2.0 * z);
    // Each face's normal into the cone the three edges span: out of the
    // material round a hole, into it round a solid corner.
    let into = |e: [f64; 3], f: [f64; 3]| {
        let [x, y, z] = unit(cross(e, f));
        if hole {
            v::<T>(x, y, z)
        } else {
            v::<T>(-x, -y, -z)
        }
    };
    let [ka, kb, kc] = k;
    [(a, b, ka, kb), (b, c, kb, kc), (c, a, kc, ka)]
        .into_iter()
        .map(|(e, f, ke, kf)| {
            if hole {
                flat(p, into(e, f), (vec(e), vec(f)), [ke, kf])
            } else {
                flat(p, into(e, f), (vec(f), vec(e)), [kf, ke])
            }
        })
        .collect()
}

/// **A sheet reaching a lens along a ray of it refuses in band**: a void
/// lens with a hole's corner, and a sliver lens with a solid corner,
/// each corner's edge on the lens plane strictly inside the wedge. One
/// order down that edge's faces may enter the lens, which nothing reads;
/// the reading refuses typed, in band, as a sheet meeting the wedge at a
/// bound of it refuses, not skipped. Red where such a sheet is passed or
/// left unread.
fn a_sheet_reaching_a_lens_along_a_ray_of_it_refuses_in_band<T: Decide>() {
    let in_band = TouchVerdict::Unread(TouchUnread::InBand);
    for p in apexes::<T>() {
        let k = edges(5);
        let (rod, bore) = rod_and_bore(p, 1.0);
        let mut void: Vec<_> = lens(p, (rod, bore), quarter([0.0, 0.0, 1.0]), [k[0], k[1]]).into();
        void.extend(box_corner(p, true, [k[2], k[3], k[4]]));
        assert_eq!(
            read(p, void),
            in_band,
            "a void lens with a hole's corner at {p:?}"
        );
        let (rod, bore) = rod_and_bore(p, 1.0);
        let mut sliver: Vec<_> =
            lens(p, (bore, rod), quarter([0.0, 0.0, 1.0]), [k[0], k[1]]).into();
        sliver.extend(box_corner(p, false, [k[2], k[3], k[4]]));
        assert_eq!(
            read(p, sliver),
            in_band,
            "a sliver lens with a solid corner at {p:?}"
        );
    }
}

#[test]
fn a_sheet_reaching_a_lens_along_a_ray_of_it_refuses_in_band_f64() {
    a_sheet_reaching_a_lens_along_a_ray_of_it_refuses_in_band::<f64>();
}

#[test]
fn a_sheet_reaching_a_lens_along_a_ray_of_it_refuses_in_band_interval() {
    a_sheet_reaching_a_lens_along_a_ray_of_it_refuses_in_band::<Interval>();
}

/// **Two sheets bounded by the same two edges on one line are no lens**:
/// a plane face and a cylinder face meeting along two line edges that
/// leave `p` one each way along `x`, the cylinder's tangent plane turned
/// off the plane about `x`, their normals opposed. Their bounds alone lie
/// on both planes; the plane's middle does not, so they are an edge's
/// two faces, which rest. Red where two sheets are taken to lie on each
/// other by their bounds alone.
fn a_dihedral_along_two_edges_on_one_line_is_no_lens<T: Decide>() {
    for p in apexes::<T>() {
        let k = edges(2);
        let x = v::<T>(2.0, 0.0, 0.0);
        let n = v::<T>(0.0, -0.8, -0.6);
        let line = |edge| Bound {
            edge,
            line: true,
            circle: false,
            bend: Some(Vec3::zero()),
        };
        let top = flat(p, v(0.0, 0.0, 1.0), (x, -x), [k[0], k[1]]);
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(p - n, v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)),
            radius: geom::Radius::fixture_at(1.0, geom_core::Tol::witness()),
        };
        let fan = TangentFan::Corner {
            d0: Dir::row(-x),
            d1: Dir::row(x),
            bounds: [line(k[1]), line(k[0])],
            spur: false,
        };
        let side = FaceSector::tangent(wall, geom_brep::FaceSense::ALONG, n, p, fan, band())
            .expect("the wall");
        let got = read(p, vec![top, side]);
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "a dihedral at {p:?}: {got:?}"
        );
    }
}

#[test]
fn a_dihedral_along_two_edges_on_one_line_is_no_lens_f64() {
    a_dihedral_along_two_edges_on_one_line_is_no_lens::<f64>();
}

#[test]
fn a_dihedral_along_two_edges_on_one_line_is_no_lens_interval() {
    a_dihedral_along_two_edges_on_one_line_is_no_lens::<Interval>();
}

/// The three horns ([`horns`]) of a thorn of material along `+x` from `p` (off the
/// lens plane `x = 0`): one order down the triangle of a line edge at
/// `0`, an arc at `(0, 1, 0)` and an arc at `(0, 0, 1)`, as
/// `second_order_rows` builds it. `along` places the thorn's own `x`,
/// `y` and `z` in the rows' frame ([`v`]).
fn thorn<T: Decide>(
    p: Point3<T>,
    keys: [EdgeKey; 3],
    along: fn([f64; 3]) -> [f64; 3],
) -> Vec<TangentPiece<T>> {
    let bends = [[0.0; 3], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(along);
    horns(p, &keys, along([2.0, 0.0, 0.0]), &bends, false)
}

/// **The horns along `ray` from `p` that bound a convex polygon one order
/// down**, its corner `i` the bend `bends[i]` of the edge `keys[i]`, a line's
/// where that is zero: a thorn of material, or a `needle` of void. The
/// surfaces are stand-ins: a horn is read by its normal and its edges' bends.
fn horns<T: Decide>(
    p: Point3<T>,
    keys: &[EdgeKey],
    ray: [f64; 3],
    bends: &[[f64; 3]],
    needle: bool,
) -> Vec<TangentPiece<T>> {
    let of = |[x, y, z]: [f64; 3]| v::<f64>(x, y, z);
    let lift = |a: Vec3<f64>| Vec3::new(T::from_f64(a.x), T::from_f64(a.y), T::from_f64(a.z));
    let n = bends.len();
    let centre = bends.iter().fold(Vec3::zero(), |sum, &b| sum + of(b)) / n as f64;
    let bound = |i: usize| {
        if bends[i] == [0.0; 3] {
            line(keys[i])
        } else {
            curve(keys[i], lift(of(bends[i])))
        }
    };
    (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            let (a, side) = (of(bends[i]), of(bends[j]) - of(bends[i]));
            let square = side.cross(of(ray)).normalize();
            let out = if square.dot(a - centre) > 0.0 {
                square
            } else {
                -square
            };
            let m = if needle { -out } else { out };
            // The face lies left of its edge out: `m × ray` runs from that
            // edge's corner to the other's.
            let ends = if side.dot(m.cross(of(ray))) > 0.0 {
                [bound(i), bound(j)]
            } else {
                [bound(j), bound(i)]
            };
            let (m, ray) = (lift(m), lift(of(ray)));
            corner_along(p, (plane(p, m), true), m, (ray, ray), ends)
        })
        .collect()
}

/// **A lens beside a thorn is read against the thorn's region**: a
/// thorn of material along `+x` touching a lens's point, its remainder
/// the thorn's horns alone, whose region round them is no material. A
/// sliver there rests; a void, which needs material round it, refuses;
/// a thorn along the lens's middle or its bound, on its closed wedge,
/// or tipped off its middle by an angle the band leaves undecided,
/// refuses in band. Red where the remainder leaves out its horns, reads
/// their region as material, or a horn on the wedge, on its bound or in
/// band of it is passed.
fn a_lens_beside_a_thorn_is_read_against_its_region<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    for p in apexes::<T>() {
        let k = edges(5);
        let with = |sheets| {
            let mut out: Vec<_> = lens(p, sheets, quarter([0.0, 0.0, 1.0]), [k[0], k[1]]).into();
            out.extend(thorn(p, [k[2], k[3], k[4]], |d| d));
            read(p, out)
        };
        let (rod, bore) = rod_and_bore(p, 1.0);
        let got = with((bore, rod));
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "a sliver beside a thorn at {p:?}: {got:?}"
        );
        let (rod, bore) = rod_and_bore(p, 1.0);
        assert_eq!(with((rod, bore)), unread, "a void beside a thorn at {p:?}");
        // The thorn along the lens's middle, on its wedge: refused in band.
        let (rod, bore) = rod_and_bore(p, 1.0);
        let mut on: Vec<_> = lens(p, (bore, rod), quarter([0.0, 0.0, 1.0]), [k[0], k[1]]).into();
        on.extend(thorn(p, [k[2], k[3], k[4]], |[a, b, c]| [b, c, a]));
        assert_eq!(
            read(p, on),
            TouchVerdict::Unread(TouchUnread::InBand),
            "a thorn along a sliver's middle at {p:?}"
        );
        // The thorn along the lens's bound, and along its middle tipped
        // off the lens plane by an angle the band leaves undecided at the
        // horn's reach: each refused in band.
        for (what, along) in [
            (
                "a thorn along a sliver's bound",
                (|d| framed([0.0, 1.0, 1.0], [1.0, 0.0, 0.0], d)) as fn([f64; 3]) -> [f64; 3],
            ),
            ("a thorn tipped in band off a sliver's middle", |d| {
                let t = (band().zero() + band().escalate()) / 4.0;
                framed([t, 0.0, 1.0], [0.0, 1.0, 0.0], d)
            }),
        ] {
            let (rod, bore) = rod_and_bore(p, 1.0);
            let mut pieces: Vec<_> =
                lens(p, (bore, rod), quarter([0.0, 0.0, 1.0]), [k[0], k[1]]).into();
            pieces.extend(thorn(p, [k[2], k[3], k[4]], along));
            assert_eq!(
                read(p, pieces),
                TouchVerdict::Unread(TouchUnread::InBand),
                "{what} at {p:?}"
            );
        }
    }
}

/// `a·d̂ + b·ê + c·(d̂ × ê)` in the rows' frame ([`v`]), `ê` the part of
/// `e` square to `d`, both made unit: a thorn's own `x`, `y` and `z`
/// placed along `d`.
fn framed(d: [f64; 3], e: [f64; 3], [a, b, c]: [f64; 3]) -> [f64; 3] {
    let unit = |[x, y, z]: [f64; 3]| {
        let n = (x * x + y * y + z * z).sqrt();
        [x / n, y / n, z / n]
    };
    let d = unit(d);
    let along = e[0] * d[0] + e[1] * d[1] + e[2] * d[2];
    let e = unit([
        e[0] - along * d[0],
        e[1] - along * d[1],
        e[2] - along * d[2],
    ]);
    let f = [
        d[1] * e[2] - d[2] * e[1],
        d[2] * e[0] - d[0] * e[2],
        d[0] * e[1] - d[1] * e[0],
    ];
    let at = |i: usize| a * d[i] + b * e[i] + c * f[i];
    [at(0), at(1), at(2)]
}

#[test]
fn a_lens_beside_a_thorn_is_read_against_its_region_f64() {
    a_lens_beside_a_thorn_is_read_against_its_region::<f64>();
}

#[test]
fn a_lens_beside_a_thorn_is_read_against_its_region_interval() {
    a_lens_beside_a_thorn_is_read_against_its_region::<Interval>();
}

/// A box corner at `p` whose face `(a, b)` lies in the lens plane
/// `x = 0` and holds the quarter about `+z` strictly inside it, its
/// third edge along `c` off that plane: three planar corners, a hole
/// (`hole`, each outward normal into the corner) or solid.
fn holding_corner<T: Decide>(
    p: Point3<T>,
    hole: bool,
    c: [f64; 3],
    k: [EdgeKey; 3],
) -> Vec<TangentPiece<T>> {
    let unit = |[x, y, z]: [f64; 3]| {
        let n = (x * x + y * y + z * z).sqrt();
        [x / n, y / n, z / n]
    };
    let cross =
        |[a, b, c]: [f64; 3], [x, y, z]: [f64; 3]| [b * z - c * y, c * x - a * z, a * y - b * x];
    let dot = |[a, b, c]: [f64; 3], [x, y, z]: [f64; 3]| a * x + b * y + c * z;
    let a = unit([0.0, 1.0, 0.1]);
    let (mut b, mut c) = (unit([0.0, -1.0, 0.1]), unit(c));
    let (mut kb, mut kc) = (k[1], k[2]);
    if dot(cross(a, b), c) < 0.0 {
        std::mem::swap(&mut b, &mut c);
        std::mem::swap(&mut kb, &mut kc);
    }
    let vec = |[x, y, z]: [f64; 3]| v::<T>(2.0 * x, 2.0 * y, 2.0 * z);
    let into = |e: [f64; 3], f: [f64; 3]| {
        let [x, y, z] = unit(cross(e, f));
        if hole {
            v::<T>(x, y, z)
        } else {
            v::<T>(-x, -y, -z)
        }
    };
    [(a, b, k[0], kb), (b, c, kb, kc), (c, a, kc, k[0])]
        .into_iter()
        .map(|(e, f, ke, kf)| {
            if hole {
                flat(p, into(e, f), (vec(e), vec(f)), [ke, kf])
            } else {
                flat(p, into(e, f), (vec(f), vec(e)), [kf, ke])
            }
        })
        .collect()
}

/// **A sheet in the lens plane holding its wedge never rests**: a box
/// corner whose face lies in the lens plane and holds the whole wedge,
/// hole or solid, its third edge either side of the plane, and a whole
/// plane `x = 0` facing either way, each beside a void and a sliver.
/// Such a sheet lies on both of the lens's sheets to first order and is
/// refused before the lens is read. Red where any reads as a rest.
fn a_sheet_holding_a_lens_never_rests<T: Decide>() {
    for p in apexes::<T>() {
        let k = edges(5);
        let lensed = |void: bool| -> Vec<TangentPiece<T>> {
            let (rod, bore) = rod_and_bore(p, 1.0);
            let sheets = if void { (rod, bore) } else { (bore, rod) };
            lens(p, sheets, quarter([0.0, 0.0, 1.0]), [k[0], k[1]]).into()
        };
        for void in [true, false] {
            for hole in [true, false] {
                for c in [[1.0, 0.0, -0.5], [-1.0, 0.0, -0.5]] {
                    let mut pieces = lensed(void);
                    pieces.extend(holding_corner(p, hole, c, [k[2], k[3], k[4]]));
                    let got = read(p, pieces);
                    assert!(
                        !matches!(got, TouchVerdict::Rest(_)),
                        "void {void}, hole {hole}, third edge {c:?} at {p:?}"
                    );
                }
            }
            for mx in [1.0, -1.0] {
                let mut pieces = lensed(void);
                pieces.push(whole(p, v(mx, 0.0, 0.0)));
                let got = read(p, pieces);
                assert!(
                    !matches!(got, TouchVerdict::Rest(_)),
                    "void {void}, the plane x = 0 facing {mx} at {p:?}"
                );
            }
        }
    }
}

#[test]
fn a_sheet_holding_a_lens_never_rests_f64() {
    a_sheet_holding_a_lens_never_rests::<f64>();
}

#[test]
fn a_sheet_holding_a_lens_never_rests_interval() {
    a_sheet_holding_a_lens_never_rests::<Interval>();
}

/// **Two planar faces on one wedge refuse before a tie of the link is
/// read**: two faces in `z = 0` on the quarter from `x` to `y`, outward
/// `±z`, bounded by the same two line edges, beside a sliver whose
/// wedge holds `y`. First order would read the faces' bound along `y`
/// inside the sliver's sheets and refuse it as unread, where the two
/// faces fold; the faces lie on each other over the quarter, which
/// refuses `Degenerate` first. Red where a slit of one wedge is read by
/// its rays alone.
fn a_slit_of_one_wedge_refuses_before_its_ties<T: Decide>() {
    for p in apexes::<T>() {
        let k = edges(4);
        let (x, y) = (v::<T>(2.0, 0.0, 0.0), v::<T>(0.0, 2.0, 0.0));
        let mut pieces: Vec<_> = lens(
            p,
            rod_and_bore(p, 1.0),
            quarter([0.0, 1.0, 0.0]),
            [k[0], k[1]],
        )
        .into();
        pieces.push(flat(p, v(0.0, 0.0, 1.0), (x, y), [k[2], k[3]]));
        pieces.push(flat(p, v(0.0, 0.0, -1.0), (y, x), [k[3], k[2]]));
        assert_eq!(
            read(p, pieces),
            TouchVerdict::Unread(TouchUnread::Degenerate),
            "a slit of one wedge beside a sliver at {p:?}"
        );
    }
}

#[test]
fn a_slit_of_one_wedge_refuses_before_its_ties_f64() {
    a_slit_of_one_wedge_refuses_before_its_ties::<f64>();
}

#[test]
fn a_slit_of_one_wedge_refuses_before_its_ties_interval() {
    a_slit_of_one_wedge_refuses_before_its_ties::<Interval>();
}

/// A face on `surface` of `Face::sense` `sense` cornered at `p`, of
/// outward unit `m`, from `d0` round to `d1` along `bounds`.
fn corner_along<T: Decide>(
    p: Point3<T>,
    (surface, sense): (geom::Surface<T>, bool),
    m: Vec3<T>,
    (d0, d1): (Vec3<T>, Vec3<T>),
    bounds: [Bound<T>; 2],
) -> TangentPiece<T> {
    let fan = TangentFan::Corner {
        d0: Dir::row(d0),
        d1: Dir::row(d1),
        bounds,
        spur: false,
    };
    FaceSector::tangent(
        surface,
        geom_brep::FaceSense::of_same_sense(sense),
        m,
        p,
        fan,
        band(),
    )
    .expect("a corner's piece")
}

/// The plane through `p` of outward unit `m`.
fn plane<T: Real>(p: Point3<T>, m: Vec3<T>) -> geom::Surface<T> {
    geom::Surface::Plane {
        frame: geom::Frame::new(p, m, m.cross(v::<T>(1.0, 0.3, 0.7)).normalize()),
    }
}

/// The edge `edge` along a line through `p`.
fn line<T: Real>(edge: EdgeKey) -> Bound<T> {
    Bound {
        edge,
        line: true,
        circle: false,
        bend: Some(Vec3::zero()),
    }
}

/// The edge `edge` along a curve bending by `bend` there.
fn curve<T: Real>(edge: EdgeKey, bend: Vec3<T>) -> Bound<T> {
    Bound {
        edge,
        line: false,
        circle: false,
        bend: Some(bend),
    }
}

/// The upright cylinder of radius `r` through `p`, its axis `r` behind
/// `p` along `turn·x` (`turn` ±1).
fn upright<T: Real>(p: Point3<T>, r: f64, turn: f64) -> geom::Surface<T> {
    upright_along(p, r, turn, v(0.0, 0.0, 1.0))
}

/// [`upright`] about the unit `axis`, square to `x`.
fn upright_along<T: Real>(p: Point3<T>, r: f64, turn: f64, axis: Vec3<T>) -> geom::Surface<T> {
    cylinder_behind(p, r, v(turn, 0.0, 0.0), axis)
}

/// **A lune about `p`** as two lune cavities kissing at their cusps
/// build it: between the upright cylinders of radii `r1 < r2` through
/// `p` ([`upright`]), over `z > 0`, from their shared cusp line `k[0]`
/// along `+z` to their arcs `k[1]` and `k[2]` along `turn·y`, where the
/// floor `z = 0` caps it with a horn between the arcs. `void`: the
/// cylinders' material outside it (a cavity); otherwise a sliver of
/// material. `turn` −1 is the lune turned a half turn about `z`. The
/// sheets part along `y` by `1/r1 − 1/r2`, along `z` not at all, and the
/// form's polar value on `y` and `z` is zero: one order down a void or a
/// sliver, pinched along the cusp line.
fn lune<T: Decide>(
    p: Point3<T>,
    radii: [f64; 2],
    turn: f64,
    void: bool,
    k: [EdgeKey; 3],
) -> Vec<TangentPiece<T>> {
    lune_at(p, radii, turn, void, k, 0.0)
}

/// [`lune`] turned by `phi` about `x`.
fn lune_at<T: Decide>(
    p: Point3<T>,
    [r1, r2]: [f64; 2],
    turn: f64,
    void: bool,
    k: [EdgeKey; 3],
    phi: f64,
) -> Vec<TangentPiece<T>> {
    let (c, s) = (phi.cos(), phi.sin());
    let y = v::<T>(0.0, 2.0 * turn * c, 2.0 * turn * s);
    let up = v::<T>(0.0, -s, c);
    let z = up * T::from_f64(2.0);
    let upright = |p, r, turn| upright_along(p, r, turn, up);
    let x = |a: f64| v::<T>(turn * a, 0.0, 0.0);
    let (a1, a2) = (curve(k[1], x(-1.0 / r1)), curve(k[2], x(-1.0 / r2)));
    if void {
        vec![
            corner_along(
                p,
                (upright(p, r1, turn), true),
                x(1.0),
                (y, z),
                [a1, line(k[0])],
            ),
            corner_along(
                p,
                (upright(p, r2, turn), false),
                x(-1.0),
                (z, y),
                [line(k[0]), a2],
            ),
            corner_along(p, (plane(p, up), true), up, (y, y), [a2, a1]),
        ]
    } else {
        vec![
            corner_along(
                p,
                (upright(p, r1, turn), false),
                x(-1.0),
                (z, y),
                [line(k[0]), a1],
            ),
            corner_along(
                p,
                (upright(p, r2, turn), true),
                x(1.0),
                (y, z),
                [a2, line(k[0])],
            ),
            corner_along(p, (plane(p, -up), true), -up, (y, y), [a1, a2]),
        ]
    }
}

/// **A lune is the void or the sliver its cap closes**: two sheets on one
/// quarter of the plane `x = 0`, pinched along their shared cusp line and
/// capped by a horn of the floor between their arcs. A void alone, two
/// voids kissing at their cusps (the two lune cavities' link), and a
/// sliver alone rest. Read against a whole plane through `p` that misses
/// the quarter (the lune turned 10° off it), a void inside the plane's material and a sliver outside it
/// rest, the other two are refused; a plane through the lune's middle
/// crosses it; a cap turned over, its normal out of a void, refuses; and
/// a horn of the arcs' edges along another ray caps no lune. Red where a
/// lune's kind is read the other way round, its cap is left in the
/// remainder's horns or found off its ray, the region round it is not
/// read, or a sheet crossing it is passed.
fn a_lune_is_the_void_or_the_sliver_its_cap_closes<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    let rests = |got: &TouchVerdict| matches!(got, TouchVerdict::Rest(_));
    for (at, p) in apexes::<T>().into_iter().enumerate() {
        let k = edges(6);
        let one = [k[0], k[1], k[2]];
        let got = read(p, lune(p, [1.0, 2.0], 1.0, true, one));
        assert!(rests(&got), "a void lune at {p:?}: {got:?}");
        let mut kissing = lune(p, [1.0, 2.0], 1.0, true, one);
        kissing.extend(lune(p, [1.0, 2.0], -1.0, true, [k[3], k[4], k[5]]));
        let got = read(p, kissing);
        assert!(rests(&got), "two void lunes kissing at {p:?}: {got:?}");
        let got = read(p, lune(p, [1.0, 2.0], 1.0, false, one));
        assert!(rests(&got), "a sliver lune at {p:?}: {got:?}");
        // The lune turned 10° about `x`, off the plane z = 0, which spans
        // the apex's `y` and `z` as [`v`] needs a whole plane to; the
        // lune's middle lies on its `+` side.
        let tilt = 10f64.to_radians();
        let n = |s: f64| v::<T>(0.0, 0.0, s);
        for (what, void, front, rests_there) in [
            ("a void in the plane's material", true, false, true),
            ("a void outside it", true, true, false),
            ("a sliver outside it", false, true, true),
            ("a sliver in its material", false, false, false),
        ] {
            let mut pieces = lune_at(p, [1.0, 2.0], 1.0, void, one, tilt);
            pieces.push(whole(p, n(if front { 1.0 } else { -1.0 })));
            let got = read(p, pieces);
            if rests_there {
                assert!(rests(&got), "{what} at {p:?}: {got:?}");
            } else {
                assert_eq!(got, unread, "{what} at {p:?}");
            }
        }
        // The plane y = z holds the lune's middle and crosses both its
        // sheets; a kilometre off on `Interval` it may read in band.
        let mut crossed = lune(p, [1.0, 2.0], 1.0, true, one);
        crossed.push(whole(
            p,
            v::<T>(0.0, 1.0, -1.0) * T::from_f64(core::f64::consts::FRAC_1_SQRT_2),
        ));
        let got = read(p, crossed);
        assert!(
            got == TouchVerdict::Crossing
                || (at == 1 && got == TouchVerdict::Unread(TouchUnread::InBand)),
            "a plane through a lune at {p:?}: {got:?}"
        );
        // The void's cap turned over: the floor's normal out of the void.
        let mut over = lune(p, [1.0, 2.0], 1.0, true, one);
        let y = v::<T>(0.0, 2.0, 0.0);
        let (a1, a2) = (
            curve(k[1], v::<T>(-1.0, 0.0, 0.0)),
            curve(k[2], v::<T>(-0.5, 0.0, 0.0)),
        );
        over[2] = corner_along(
            p,
            (plane(p, v(0.0, 0.0, -1.0)), true),
            v(0.0, 0.0, -1.0),
            (y, y),
            [a1, a2],
        );
        assert_eq!(read(p, over), unread, "a void's cap turned over at {p:?}");
        // A horn of the two arcs' edges along `−y`, none along `+y`: no
        // cap, so no lune, and its sheets stay on each other.
        let mut elsewhere = lune(p, [1.0, 2.0], 1.0, true, one);
        elsewhere[2] = corner_along(
            p,
            (plane(p, v(0.0, 0.0, 1.0)), true),
            v(0.0, 0.0, 1.0),
            (-y, -y),
            [a1, a2],
        );
        assert_eq!(
            read(p, elsewhere),
            unread,
            "a horn of the arcs' edges along another ray at {p:?}"
        );
    }
}

#[test]
fn a_lune_is_the_void_or_the_sliver_its_cap_closes_f64() {
    a_lune_is_the_void_or_the_sliver_its_cap_closes::<f64>();
}

#[test]
fn a_lune_is_the_void_or_the_sliver_its_cap_closes_interval() {
    a_lune_is_the_void_or_the_sliver_its_cap_closes::<Interval>();
}

/// **The rod and the bore of [`rod_and_bore`] on one wedge**, from the
/// curve they share along `(0, s0.0, s0.1)` (a pinch) to a cap along the
/// unit `(0, u1.0, u1.1)`, each face's corner there bounded by its own
/// arc of the floor's plane, which holds `u1` and `x`; the floor's horn
/// faces into the wedge. The sheets part there by `u1.1² − u1.0²`, and
/// the form's polar value on the two rays is `s0.1·u1.1 − s0.0·u1.0` over
/// `√2`.
fn capped<T: Decide>(
    p: Point3<T>,
    s0: (f64, f64),
    u1: (f64, f64),
    k: [EdgeKey; 3],
) -> Vec<TangentPiece<T>> {
    let (rod, bore) = rod_and_bore(p, 1.0);
    let r = |(a, b): (f64, f64)| v::<T>(0.0, 2.0 * a, 2.0 * b);
    let shared = curve(k[0], v::<T>(-0.5, 0.0, 0.0));
    let (on_rod, on_bore) = (
        curve(k[1], v::<T>(-u1.1 * u1.1, 0.0, 0.0)),
        curve(k[2], v::<T>(-u1.0 * u1.0, 0.0, 0.0)),
    );
    // The floor's normal: square to `u1` in the plane `x = 0`, toward
    // the wedge's middle. Its horn turns from the arc bending less toward
    // `−x` to the one bending more about `m × u1`, which is `−x` where
    // the normal is `(0, −u1.1, u1.0)` and `+x` where it is turned over.
    let (mid_y, mid_z) = (s0.0 / 2f64.sqrt() + u1.0, s0.1 / 2f64.sqrt() + u1.1);
    let side = if -u1.1 * mid_y + u1.0 * mid_z > 0.0 {
        1.0
    } else {
        -1.0
    };
    let m = v::<T>(0.0, -side * u1.1, side * u1.0);
    let (rod_bend, bore_bend) = (u1.1 * u1.1, u1.0 * u1.0);
    let rod_last = (rod_bend > bore_bend) == (side > 0.0);
    let ends = if rod_last {
        [on_bore, on_rod]
    } else {
        [on_rod, on_bore]
    };
    vec![
        corner_along(
            p,
            (rod, true),
            v(1.0, 0.0, 0.0),
            (r(u1), r(s0)),
            [on_rod, shared],
        ),
        corner_along(
            p,
            (bore, false),
            v(-1.0, 0.0, 0.0),
            (r(s0), r(u1)),
            [shared, on_bore],
        ),
        corner_along(p, (plane(p, m), true), m, (r(u1), r(u1)), ends),
    ]
}

/// **A lune the bends do not decide is not read**. The rod and the bore
/// capped along `z` from their curve along `(0, −1, 1)` rest, a void;
/// capped along `(0, 0.2, −1)` from their curve along `(0, 1, 1)` they
/// part at both ends the same way but cross inside the wedge (the form's
/// polar value on its rays has the other sign), and are not read; so are
/// they on the quarter from `y` to `z` capped at both ends, parting one
/// way at one cap and the other way at the other. A lune
/// whose second sheet does not hold the cusp line (its cylinder turned
/// 30° off it) is not read. A void just past the escalation at its cap
/// rests, and with its second plane leaning off the first by nine tenths
/// of the band's zero there it refuses in band: the lean is charged. A curved
/// sheet tangent to the floor along the cap's ray, bending away under it,
/// refuses in band: the cut there does not read the cap. Red where the
/// polar value, the pinch, the caps' agreement or the charge is not read,
/// or another sheet at a cap's ray is passed.
fn a_lune_the_bends_do_not_decide_is_not_read<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    let zero = band().zero();
    let unit = |(a, b): (f64, f64)| {
        let n = f64::hypot(a, b);
        (a / n, b / n)
    };
    for p in apexes::<T>() {
        let k = edges(3);
        let one = [k[0], k[1], k[2]];
        let got = read(p, capped(p, (-1.0, 1.0), (0.0, 1.0), one));
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "the rod and the bore capped along z at {p:?}: {got:?}"
        );
        assert_eq!(
            read(p, capped(p, (1.0, 1.0), unit((0.2, -1.0)), one)),
            unread,
            "sheets crossing inside the wedge at {p:?}"
        );
        // The rod and the bore on the quarter from `y` to `z`, capped at
        // both: the bore stands past the rod by `−1` at `y` and `+1` at `z`,
        // so the sheets cross between them.
        let (y, z) = (v::<T>(0.0, 2.0, 0.0), v::<T>(0.0, 0.0, 2.0));
        let k5 = edges(4);
        let (rod_y, rod_z) = (
            curve(k5[0], Vec3::zero()),
            curve(k5[1], v::<T>(-1.0, 0.0, 0.0)),
        );
        let (bore_y, bore_z) = (
            curve(k5[2], v::<T>(-1.0, 0.0, 0.0)),
            curve(k5[3], Vec3::zero()),
        );
        let (rod, bore) = rod_and_bore(p, 1.0);
        let (up, side) = (v::<T>(0.0, 0.0, 1.0), v::<T>(0.0, 1.0, 0.0));
        let crossed = vec![
            corner_along(p, (rod, true), v(1.0, 0.0, 0.0), (y, z), [rod_y, rod_z]),
            corner_along(
                p,
                (bore, false),
                v(-1.0, 0.0, 0.0),
                (z, y),
                [bore_z, bore_y],
            ),
            corner_along(p, (plane(p, up), true), up, (y, y), [rod_y, bore_y]),
            corner_along(p, (plane(p, side), true), side, (z, z), [rod_z, bore_z]),
        ];
        assert_eq!(
            read(p, crossed),
            unread,
            "sheets parting each way at two caps at {p:?}"
        );
        // The second sheet's cylinder turned 30° off the cusp line about
        // `x`: it bends `sin²30°/2` along `z`, its arc `cos²30°/2` along `y`.
        let psi = 30f64.to_radians();
        let turned = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                p - v::<T>(2.0, 0.0, 0.0),
                v(0.0, psi.sin(), psi.cos()),
                v(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture_at(2.0, geom_core::Tol::witness()),
        };
        let mut off = lune(p, [1.0, 2.0], 1.0, true, one);
        let arc = curve(k[2], v::<T>(-psi.cos().powi(2) / 2.0, 0.0, 0.0));
        off[1] = corner_along(
            p,
            (turned, false),
            v(-1.0, 0.0, 0.0),
            (z, y),
            [line(k[0]), arc],
        );
        off[2] = corner_along(
            p,
            (plane(p, v(0.0, 0.0, 1.0)), true),
            v(0.0, 0.0, 1.0),
            (y, y),
            [arc, curve(k[1], v::<T>(-1.0, 0.0, 0.0))],
        );
        assert_eq!(
            read(p, off),
            unread,
            "a cusp line one sheet leaves at {p:?}"
        );
        // The arm is 2 (`l²/2 = 2`): the sheets part at the cap by
        // `2·(1/r1 − 1/r2)`, here just past the escalation.
        let gap = (band().escalate() + 0.5 * zero) / 2.0;
        let r1 = 1.0 / (1.0 + gap);
        let lean = 0.9 * zero / 2.0;
        let thin = |lean: f64| {
            let mut out = lune(p, [r1, 1.0], 1.0, true, one);
            let back = v::<T>(-(1.0 - lean * lean).sqrt(), lean, 0.0);
            out[1] = corner_along(
                p,
                (upright(p, 1.0, 1.0), false),
                back,
                (z, y),
                [line(k[0]), curve(k[2], v::<T>(-1.0, 0.0, 0.0))],
            );
            out
        };
        let got = read(p, thin(0.0));
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "a void just past the escalation at {p:?}: {got:?}"
        );
        assert_eq!(
            read(p, thin(lean)),
            TouchVerdict::Unread(TouchUnread::InBand),
            "the void with its second plane leaning at {p:?}"
        );
        // A cylinder along `x` under the floor, tangent to it at `p`,
        // its material above: in the cut along `y` a line below the cap.
        let under = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                p - v::<T>(0.0, 0.0, 3.0),
                v(1.0, 0.0, 0.0),
                v(0.0, 0.0, 1.0),
            ),
            radius: geom::Radius::fixture_at(3.0, geom_core::Tol::witness()),
        };
        let fan = TangentFan::Inside {
            reach: ex(2.0),
            frame: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
        };
        let mut crowded = lune(p, [1.0, 2.0], 1.0, true, one);
        crowded.push(
            FaceSector::tangent(
                under,
                geom_brep::FaceSense::AGAINST,
                v(0.0, 0.0, -1.0),
                p,
                fan,
                band(),
            )
            .expect("a whole sheet"),
        );
        assert_eq!(
            read(p, crowded),
            TouchVerdict::Unread(TouchUnread::InBand),
            "a sheet along a cap's ray at {p:?}"
        );
    }
}

#[test]
fn a_lune_the_bends_do_not_decide_is_not_read_f64() {
    a_lune_the_bends_do_not_decide_is_not_read::<f64>();
}

#[test]
fn a_lune_the_bends_do_not_decide_is_not_read_interval() {
    a_lune_the_bends_do_not_decide_is_not_read::<Interval>();
}

/// **A crescent's walls, read at its floor's rim**: `A`'s wall, the
/// upright cylinder of radius `ra` through `p` ([`upright`]), stands in
/// `B`'s, of radius 2, over `z > 0`, tangent along their common ruling,
/// `B`'s wall split there by its line edges along `±z` and `A`'s by its
/// seam along `+z`; `A`'s floor `z = 0` closes it below, its rim one
/// circle through `p` along `±y`. `B ∖ A` near `p`: the crescent's two
/// slivers between the walls, each running into `B`'s material under the
/// floor at the rim. Each sliver is a lune whose `B` sheet runs on past
/// the rim (a mouth).
fn crescent<T: Decide>(p: Point3<T>, ra: f64, k: [EdgeKey; 4]) -> Vec<TangentPiece<T>> {
    crescent_cut(
        p,
        ra,
        k,
        Rim {
            tilt: 0.0,
            held: false,
        },
    )
}

/// How a [`crescent_cut`]'s rim meets `B`'s wall.
#[derive(Clone, Copy, Debug)]
struct Rim {
    /// The floor turned by this about `x`, its rim along
    /// `±(0, cos, −sin)`.
    tilt: f64,
    /// `B`'s wall held inside its one line edge along `±z`, the point no
    /// vertex of it: two half planes whose fans are drawn off the edge.
    /// Otherwise a corner on each side.
    held: bool,
}

/// [`crescent`] with its rim as `cut` says.
fn crescent_cut<T: Decide>(
    p: Point3<T>,
    ra: f64,
    k: [EdgeKey; 4],
    cut: Rim,
) -> Vec<TangentPiece<T>> {
    let (s, c) = cut.tilt.sin_cos();
    let (y, z) = (v::<T>(0.0, 2.0 * c, -2.0 * s), v::<T>(0.0, 0.0, 2.0));
    let [up, down, seam, rim] = k;
    let rim = curve(rim, v::<T>(-c * c / ra, 0.0, 0.0));
    let outer = |d0: Vec3<T>, d1, ends: [EdgeKey; 2]| {
        let (wall, m) = (upright(p, 2.0, 1.0), v(1.0, 0.0, 0.0));
        if cut.held {
            let fan = TangentFan::Edge {
                on: Dir::at(geom_core::UnitVec3::along(d0), ex(2.0)),
                edge: line(up),
                ends: None,
            };
            let sense = geom_brep::FaceSense::of_same_sense(true);
            FaceSector::tangent(wall, sense, m, p, fan, band()).expect("a half plane")
        } else {
            corner_along(p, (wall, true), m, (d0, d1), ends.map(line))
        }
    };
    let inner = |d0, d1, ends| {
        corner_along(
            p,
            (upright(p, ra, 1.0), false),
            v(-1.0, 0.0, 0.0),
            (d0, d1),
            ends,
        )
    };
    let n = v::<T>(0.0, s, c);
    vec![
        outer(-z, z, [down, up]),
        outer(z, -z, [up, down]),
        inner(z, y, [line(seam), rim]),
        inner(-y, z, [rim, line(seam)]),
        corner_along(p, (plane(p, n), true), n, (y, -y), [rim, rim]),
    ]
}

/// **A crescent's slivers open into the material at its rim**: `A` of
/// radius 1 in `B` ([`crescent`]) rests, each sliver read as a lune whose
/// `B` sheet runs on past the rim, the rest of `B`'s wall bounded there
/// by the rim. A plane through a sliver's middle crosses it; `A` of
/// radius 3 stands outside `B` and the floor crosses `B`'s wall in the cut
/// at the rim; and `A` of a radius the band does not part from `B`'s is
/// not read. Red where a mouth is not read, `B`'s wall is not cut short in
/// the remainder, or a sliver's kind is read the other way round.
fn a_crescents_slivers_open_into_the_material_at_its_rim<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    let zero = band().zero();
    for (at, p) in apexes::<T>().into_iter().enumerate() {
        let k = edges(4);
        let k = [k[0], k[1], k[2], k[3]];
        let got = read(p, crescent(p, 1.0, k));
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "a crescent at {p:?}: {got:?}"
        );
        let mut crossed = crescent(p, 1.0, k);
        crossed.push(whole(
            p,
            v::<T>(0.0, 1.0, -1.0) * T::from_f64(core::f64::consts::FRAC_1_SQRT_2),
        ));
        let got = read(p, crossed);
        assert!(
            got == TouchVerdict::Crossing
                || (at == 1 && got == TouchVerdict::Unread(TouchUnread::InBand)),
            "a plane through a crescent's sliver at {p:?}: {got:?}"
        );
        assert_eq!(read(p, crescent(p, 3.0, k)), unread, "A outside B at {p:?}");
        // The arm is 2: radii parting the sheets by a tenth of the zero.
        let near = 1.0 / (0.5 + 0.05 * zero);
        assert_eq!(
            read(p, crescent(p, near, k)),
            unread,
            "A's wall in band of B's at {p:?}"
        );
    }
}

#[test]
fn a_crescents_slivers_open_into_the_material_at_its_rim_f64() {
    a_crescents_slivers_open_into_the_material_at_its_rim::<f64>();
}

#[test]
fn a_crescents_slivers_open_into_the_material_at_its_rim_interval() {
    a_crescents_slivers_open_into_the_material_at_its_rim::<Interval>();
}

/// **A running sheet is cut where its partner ends, whichever rays its
/// fan was drawn with** ([`crescent_cut`]): `B`'s wall a corner on each
/// side of its edge or held inside it, the rim square to the walls'
/// ruling or leaning either way, the crescent rests; and a plane through
/// a sliver's middle, or through `B`'s wall past the rim, is a crossing.
/// Red where a mouth is found only on a ray of the running sheet's own fan.
fn a_running_sheet_is_cut_where_its_partner_ends<T: Decide>() {
    let p = apexes::<T>()[0];
    let k = edges(4);
    let k = [k[0], k[1], k[2], k[3]];
    for held in [false, true] {
        for tilt in [0.0, 0.3, -0.7, 1.1] {
            let cut = Rim { tilt, held };
            let of = |ra| crescent_cut::<T>(p, ra, k, cut);
            let got = read(p, of(1.0));
            assert!(matches!(got, TouchVerdict::Rest(_)), "{cut:?}: {got:?}");
            // The plane holding `x` and the ray at `at` from `+y` toward `+z`.
            let through = |at: f64| {
                let mut link = of(1.0);
                link.push(whole(p, v::<T>(0.0, -at.sin(), at.cos())));
                read(p, link)
            };
            // Halfway from the rim up to the ruling; and just past the rim.
            for at in [0.5 * (core::f64::consts::FRAC_PI_2 - tilt), -tilt - 0.2] {
                assert_eq!(
                    through(at),
                    TouchVerdict::Crossing,
                    "{cut:?}, a plane at {at}"
                );
            }
        }
    }
}

/// Where [`slot`]'s edges stand, in degrees from `+y` toward `+z`. Its lens
/// starts where the rod and the bore share an edge: at 45, or at 0 along a
/// ruling of both.
#[derive(Clone, Copy, Debug)]
struct Slot {
    /// The bore's edge, where the lens opens into the slot.
    mouth: f64,
    /// The rod's edge, where the slot ends.
    end: f64,
    /// The edges between two faces of the rod, each off its wall's two
    /// ends, in turn from the lens.
    seams: [Option<f64>; 2],
    /// An edge between two faces of the bore.
    bore_seam: Option<f64>,
    /// The slot below the rod's wall, in its material, not above it.
    below: bool,
    /// The bore's wall of radius 2 about the rod's own direction, the two
    /// tangent along the ruling at 0.
    ruled: bool,
    /// The picture turned over about the plane `z = 0`, so the lens is the
    /// last part of the rod's fan and not its first.
    mirrored: bool,
}

/// **A slot that opens from a lens**: the rod's wall (radius 1, axis `y`,
/// outward `+x`) from their shared edge round to `end`, the bore's (radius
/// 1, axis `z`, its material above) from the same edge round to `mouth`, and
/// a plane wall square to them at `mouth` and one at `end`. The bore stands
/// `sin² − cos²` over the rod at an angle: above it from 45 to 135 degrees,
/// where the slot above is a body, and through it at 135. `ruled`, it
/// stands `sin²/2` over it.
fn slot<T: Decide>(p: Point3<T>, at: Slot) -> Vec<TangentPiece<T>> {
    let flip = if at.mirrored { -1.0 } else { 1.0 };
    let k = edges(7);
    let [on_rod, on_bore] = {
        let mut keys = slotmap::SlotMap::<crate::SurfaceKey, ()>::with_key();
        [keys.insert(()), keys.insert(())]
    };
    let ray = |deg: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        v::<T>(0.0, 2.0 * c, 2.0 * flip * s)
    };
    let bent = |edge, deg: f64, rod: bool| {
        let (s, c) = deg.to_radians().sin_cos();
        let bend = match (rod, at.ruled) {
            (true, _) => -s * s,
            (false, false) => -c * c,
            (false, true) => -s * s / 2.0,
        };
        curve(edge, v(bend, 0.0, 0.0))
    };
    // Counterclockwise from the first end to the second, or, turned over,
    // from the second to the first.
    let face = |wall, m, a: (Vec3<T>, Bound<T>), b: (Vec3<T>, Bound<T>)| {
        let (a, b) = if at.mirrored { (b, a) } else { (a, b) };
        corner_along(p, wall, m, (a.0, b.0), [a.1, b.1])
    };
    let (rod, mut bore) = rod_and_bore(p, 1.0);
    if at.ruled {
        bore = cylinder(p, v(0.0, 1.0, 0.0), 2.0);
    }
    let x = v::<T>(1.0, 0.0, 0.0);
    let up = (
        x * T::from_f64(if at.below { -2.0 } else { 2.0 }),
        line(k[4]),
    );
    // The plane wall at an angle, facing counterclockwise or back.
    let wall = |deg: f64, edge, ahead: bool| {
        let (s, c) = deg.to_radians().sin_cos();
        let to = if ahead { 1.0 } else { -1.0 };
        let n = v::<T>(0.0, -s * to, c * to * flip);
        let ends = (ray(deg), edge);
        let (a, b) = if ahead == at.below {
            (ends, up)
        } else {
            (up, ends)
        };
        face((plane(p, n), true), n, a, b)
    };
    let shared = if at.ruled {
        (ray(0.0), line(k[0]))
    } else {
        (ray(45.0), bent(k[0], 45.0, true))
    };
    let (mouth, end) = (bent(k[1], at.mouth, false), bent(k[2], at.end, true));
    let mut out = vec![
        wall(at.mouth, mouth, !at.below),
        wall(at.end, end, at.below),
    ];
    let mut from = shared;
    for (deg, edge) in at.seams.into_iter().zip([k[3], k[5]]) {
        let Some(deg) = deg else { continue };
        let seam = (ray(deg), bent(edge, deg, true));
        out.push(face((rod.clone(), true), x, from, seam).on_carrier(on_rod));
        from = seam;
    }
    out.push(face((rod, true), x, from, (ray(at.end), end)).on_carrier(on_rod));
    let mut from = (ray(at.mouth), mouth);
    if let Some(deg) = at.bore_seam {
        let seam = (ray(deg), bent(k[6], deg, false));
        out.push(face((bore.clone(), false), -x, from, seam).on_carrier(on_bore));
        from = seam;
    }
    out.push(face((bore, false), -x, from, shared).on_carrier(on_bore));
    out
}

/// **A sheet that runs on is read by its own bound and its partner's
/// bends, at any angle** ([`slot`]). The slot rests: with the rod's fan
/// under half a turn past the lens, nearly a whole turn, or bounded by a
/// seam inside the slot; the lens pinched on two carriers' crossing, or on a
/// ruling of both that stands over the mouth's edge; its first part or its
/// last. It is not read where the bore's wall comes back through the rod's
/// inside the lens, though each end alone is fine; nor is a crescent whose
/// cusp line is no line edge, so that nothing says the walls are tangent
/// along it. Both are pairs [`second_order::lenses`] finds and refuses. Red
/// where the fan is cut in a wedge that does not hold the ray, or the rest
/// of the sheet is bounded by the wrong edge.
fn a_running_sheet_is_read_by_its_own_bound_and_its_partners_bends<T: Decide>() {
    let refused = Some(TouchUnread::Curved(CurvedUnread::Unreadable));
    let p = Point3::<T>::origin();
    for mirrored in [false, true] {
        for (mouth, end, seam, ruled) in [
            (100.0, 170.0, None, false),
            (100.0, 170.0, None, true),
            (100.0, 250.0, None, false),
            (70.0, 380.0, None, false),
            (100.0, 380.0, None, false),
            (100.0, 250.0, Some(200.0), false),
        ] {
            let at = Slot {
                mouth,
                end,
                seams: [seam, None],
                bore_seam: None,
                below: false,
                ruled,
                mirrored,
            };
            let got = read(p, slot(p, at));
            assert!(matches!(got, TouchVerdict::Rest(_)), "{at:?}: {got:?}");
        }
        let at = Slot {
            mouth: 160.0,
            end: 250.0,
            seams: [None; 2],
            bore_seam: None,
            below: true,
            ruled: false,
            mirrored,
        };
        let through = slot(p, at);
        let cusp = {
            let k = edges(3);
            crescent(p, 1.0, [k[0], k[1], k[0], k[2]])
                .into_iter()
                .map(|piece| match piece {
                    TangentPiece::Sector(mut s) => {
                        let bounds = s.face.tangent.as_mut().and_then(|t| t.bounds.as_mut());
                        for b in bounds.into_iter().flatten() {
                            b.line = false;
                        }
                        TangentPiece::Sector(s)
                    }
                    piece => piece,
                })
                .collect::<Vec<_>>()
        };
        for (what, pieces) in [
            ("back through it", through),
            ("a cusp that is no line", cusp),
        ] {
            let link = Link::of_tangent(p, pieces).expect("a link");
            let pairs = second_order::lenses(&link, Reading::plain(band())).err();
            assert_eq!(pairs, refused, "{what}, mirrored {mirrored}");
            let got = rest::one_material_tangent(&link, band());
            assert!(matches!(got, TouchVerdict::Unread(_)), "{what}: {got:?}");
        }
    }
}

#[test]
fn a_running_sheet_is_read_by_its_own_bound_and_its_partners_bends_f64() {
    a_running_sheet_is_read_by_its_own_bound_and_its_partners_bends::<f64>();
}

#[test]
fn a_running_sheet_is_read_by_its_own_bound_and_its_partners_bends_interval() {
    a_running_sheet_is_read_by_its_own_bound_and_its_partners_bends::<Interval>();
}

/// **A crossing beside sheets that do not read is a crossing.** `B`'s wall
/// of radius 2 held inside its ruling, `A`'s of radius 1 in it, and a plane
/// across both. Alone, neither pose is read: `A`'s wall in four quarters,
/// two of them on each half of `B`'s (a sector in two pairs); and a
/// crescent whose sliver a second seam cuts, so that a part of `A`'s wall
/// lies on what is left of `B`'s. Red where an unread pair answers for the
/// link before the plane is read.
fn a_crossing_beside_an_unread_pair_is_a_crossing<T: Decide>() {
    let p = Point3::<T>::origin();
    let (y, z) = (v::<T>(0.0, 2.0, 0.0), v::<T>(0.0, 0.0, 2.0));
    let k = edges(6);
    let arc = |edge, bend: f64| curve(edge, v::<T>(-bend, 0.0, 0.0));
    let inner = |d0, d1, ends| {
        let wall = (upright(p, 1.0, 1.0), false);
        corner_along(p, wall, v(-1.0, 0.0, 0.0), (d0, d1), ends)
    };
    let held = Rim {
        tilt: 0.0,
        held: true,
    };
    let crescent = || crescent_cut(p, 1.0, [k[0], k[1], k[2], k[3]], held);
    let (up, down, one, two) = (line(k[2]), line(k[3]), arc(k[4], 1.0), arc(k[5], 1.0));
    let mut quarters = crescent();
    quarters.truncate(2);
    quarters.extend([
        inner(z, y, [up, one]),
        inner(y, -z, [one, down]),
        inner(-z, -y, [down, two]),
        inner(-y, z, [two, up]),
    ]);
    let mut cut = crescent();
    cut.remove(2);
    let (seam, rim) = (arc(k[4], 0.5), arc(k[3], 1.0));
    cut.extend([inner(z, y + z, [up, seam]), inner(y + z, y, [seam, rim])]);
    for (what, mut link) in [("four quarters", quarters), ("a cut sliver", cut)] {
        let leaning = v::<T>(0.0, 0.3f64.cos(), 0.3f64.sin());
        link.push(whole(p, leaning));
        let made = Link::of_tangent(p, link).expect("a link");
        let pairs = second_order::lenses(&made, Reading::plain(band()));
        assert!(
            what != "four quarters" || pairs.is_err(),
            "{what}: a sector in two pairs"
        );
        let got = rest::one_material_tangent(&made, band());
        assert_eq!(got, TouchVerdict::Crossing, "{what}");
    }
}

#[test]
fn a_crossing_beside_an_unread_pair_is_a_crossing_f64() {
    a_crossing_beside_an_unread_pair_is_a_crossing::<f64>();
}

#[test]
fn a_crossing_beside_an_unread_pair_is_a_crossing_interval() {
    a_crossing_beside_an_unread_pair_is_a_crossing::<Interval>();
}

/// **Two parts of one wall are no pair**: a cylinder's wall cut into a
/// quarter and the other three, facing one way, the ends of each on the
/// other's, or each past the other's near end, which is one sheet twice.
/// Neither lies on the other. Red where a wedge is taken as held, or as
/// shared, without its being so the other way round.
#[test]
fn a_wall_and_the_rest_of_it_are_no_pair() {
    let k = edges(2);
    let (y, z) = (v::<f64>(0.0, 2.0, 0.0), v::<f64>(0.0, 0.0, 2.0));
    let rim = curve(k[0], v(-1.0, 0.0, 0.0));
    let part = |dirs, ends| {
        let wall = (upright(Point3::origin(), 1.0, 1.0), true);
        corner_along(Point3::origin(), wall, v(1.0, 0.0, 0.0), dirs, ends)
    };
    let past = (y * 0.2 + z, y + z);
    for (what, other) in [("the rest", (z, y)), ("and an end of it twice", past)] {
        let link = vec![
            part((y, z), [rim, line(k[1])]),
            part(other, [line(k[1]), rim]),
        ];
        let link = Link::of_tangent(Point3::origin(), link).expect("a link");
        let pairs = second_order::lenses(&link, Reading::plain(band()));
        assert_eq!(pairs.map(|pairs| pairs.len()), Ok(0), "{what}");
    }
}

#[test]
fn a_running_sheet_is_cut_where_its_partner_ends_f64() {
    a_running_sheet_is_cut_where_its_partner_ends::<f64>();
}

#[test]
fn a_running_sheet_is_cut_where_its_partner_ends_interval() {
    a_running_sheet_is_cut_where_its_partner_ends::<Interval>();
}

/// **A lens whose one sheet a seam cuts is read as if it were whole**
/// ([`super::second_order::joined`]): the rod against the bore over a
/// quarter turn, the bore's side two faces of one carrier that meet along
/// an edge inside the wedge, a ruling or a curve off it. It rests, and a
/// plane through the lens crosses. Two carriers, two senses, or a carrier
/// no key names are not joined, and the lens refuses; so does one whose
/// sheets lie on one cylinder. Red where the two sides are not joined, or
/// are joined for less than one key and one sense.
fn a_seam_across_a_lens_is_no_edge_of_its_sheet<T: Decide>() {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    let keys = {
        let mut keys = slotmap::SlotMap::<crate::SurfaceKey, ()>::with_key();
        [keys.insert(()), keys.insert(()), keys.insert(())]
    };
    let k = edges(3);
    let arc = |e| curve(e, v::<T>(-0.5, 0.0, 0.0));
    let (d0, d1) = quarter::<T>([0.0, 0.0, 2.0]);
    for (at, p) in apexes::<T>().into_iter().enumerate() {
        let (rod, bore) = rod_and_bore(p, 1.0);
        let cut = |other: &geom::Surface<T>,
                   lean: f64,
                   sides: [(Option<crate::SurfaceKey>, bool); 2]| {
            let seam = v::<T>(0.0, 2.0 * lean.sin(), 2.0 * lean.cos());
            let edge = if lean == 0.0 { line(k[2]) } else { arc(k[2]) };
            let half = |dirs, ends, (key, sense)| {
                let piece = corner_along(p, (other.clone(), sense), v(-1.0, 0.0, 0.0), dirs, ends);
                match key {
                    Some(key) => piece.on_carrier(key),
                    None => piece,
                }
            };
            vec![
                corner(
                    p,
                    (rod.clone(), true),
                    v(1.0, 0.0, 0.0),
                    (d0, d1),
                    [k[0], k[1]],
                )
                .on_carrier(keys[2]),
                half((d1, seam), [arc(k[1]), edge], sides[0]),
                half((seam, d0), [edge, arc(k[0])], sides[1]),
            ]
        };
        let one = [(Some(keys[0]), false); 2];
        for lean in [0.0, 0.3, -0.5] {
            let got = read(p, cut(&bore, lean, one));
            assert!(
                matches!(got, TouchVerdict::Rest(_)),
                "a seam {lean} off the ruling at {p:?}: {got:?}"
            );
            let mut crossed = cut(&bore, lean, one);
            crossed.push(whole(p, v::<T>(0.0, 0.1f64.cos(), 0.1f64.sin())));
            let got = read(p, crossed);
            assert!(
                got == TouchVerdict::Crossing
                    || (at == 1 && got == TouchVerdict::Unread(TouchUnread::InBand)),
                "a plane through the lens, a seam {lean} off at {p:?}: {got:?}"
            );
            for (what, sides) in [
                (
                    "two carriers",
                    [(Some(keys[0]), false), (Some(keys[1]), false)],
                ),
                (
                    "two senses",
                    [(Some(keys[0]), false), (Some(keys[0]), true)],
                ),
                ("no carrier", [(None, false), (None, false)]),
            ] {
                assert_eq!(
                    read(p, cut(&bore, lean, sides)),
                    unread,
                    "{what}, {lean} at {p:?}"
                );
            }
            assert_eq!(
                read(p, cut(&rod, lean, one)),
                unread,
                "one cylinder, {lean} at {p:?}"
            );
        }
    }
}

#[test]
fn a_seam_across_a_lens_is_no_edge_of_its_sheet_f64() {
    a_seam_across_a_lens_is_no_edge_of_its_sheet::<f64>();
}

#[test]
fn a_seam_across_a_lens_is_no_edge_of_its_sheet_interval() {
    a_seam_across_a_lens_is_no_edge_of_its_sheet::<Interval>();
}

/// **Two sides of one edge that leaves the point twice are joined only
/// along one ray** ([`super::second_order::joined`]). An edge closed at
/// `p` bounds two faces of one carrier there, one ending where it leaves
/// and the other beginning where it comes back, 0.6 apart: between them
/// the carrier holds no face, so nothing joins, though the edge and the
/// key are one. On one ray they are a seam's two sides and join. Red where
/// the edge alone is asked for.
#[test]
fn an_edge_that_leaves_twice_is_no_seam_between_its_two_rays() {
    let p = Point3::<f64>::origin();
    let mut keys = slotmap::SlotMap::<crate::SurfaceKey, ()>::with_key();
    let wall = keys.insert(());
    let k = edges(3);
    let arc = |e| curve(e, v::<f64>(-0.5, 0.0, 0.0));
    let (d0, d1) = quarter::<f64>([0.0, 0.0, 2.0]);
    let (rod, bore) = rod_and_bore(p, 1.0);
    let joins = |leans: [f64; 2]| {
        let [out, back] = leans.map(|a| v::<f64>(0.0, 2.0 * a.sin(), 2.0 * a.cos()));
        let half = |dirs, ends| {
            corner_along(p, (bore.clone(), false), v(-1.0, 0.0, 0.0), dirs, ends).on_carrier(wall)
        };
        let whole = (rod.clone(), true);
        let pieces = vec![
            corner(p, whole, v(1.0, 0.0, 0.0), (d0, d1), [k[0], k[1]]),
            half((d1, out), [arc(k[1]), arc(k[2])]),
            half((back, d0), [arc(k[2]), arc(k[0])]),
        ];
        let link = Link::of_tangent(p, pieces).expect("a link");
        second_order::joined(&link, Reading::plain(band())).is_some()
    };
    assert!(joins([0.0, 0.0]), "a seam on one ray");
    assert!(!joins([-0.3, 0.3]), "an edge that leaves twice");
}

/// **A seam reads as if it were not there, wherever it stands**
/// ([`slot`]). It is joined where the lens's other sheet runs over it, and
/// where that sheet ends along it by an edge of its own that only leaves
/// that way, on either side; a seam in the other sheet beside it changes
/// nothing, nor do two. The slot that comes back through the rod refuses
/// with a seam as without, and a plane along the seam crosses it. A crescent's cusp line is where its two walls
/// meet, each wall two faces of one carrier, and stays: it rests. Red where
/// a seam is joined only strictly inside the other sheet, a cusp line is
/// joined, or a joined fan keeps the seam's ray.
fn a_seam_reads_as_if_it_were_not_there<T: Decide>() {
    let p = Point3::<T>::origin();
    for mirrored in [false, true] {
        let of = |mouth, end, below| Slot {
            mouth,
            end,
            seams: [None; 2],
            bore_seam: None,
            below,
            ruled: false,
            mirrored,
        };
        let open = of(90.0, 250.0, false);
        for (what, seams, bore_seam) in [
            (
                "along the arc that ends the other sheet",
                [Some(90.0), None],
                None,
            ),
            ("run over", [Some(70.0), None], None),
            ("both sheets' on one ray", [Some(70.0), None], Some(70.0)),
            ("two", [Some(60.0), Some(90.0)], None),
            (
                "two and the other sheet's",
                [Some(60.0), Some(80.0)],
                Some(70.0),
            ),
        ] {
            let at = Slot {
                seams,
                bore_seam,
                ..open
            };
            let got = read(p, slot(p, at));
            assert!(
                matches!(got, TouchVerdict::Rest(_)),
                "{what}, {at:?}: {got:?}"
            );
        }
        let through = of(160.0, 250.0, true);
        let at = Slot {
            seams: [Some(160.0), None],
            ..through
        };
        assert_eq!(read(p, slot(p, at)), read(p, slot(p, through)), "{at:?}");
        assert!(matches!(read(p, slot(p, at)), TouchVerdict::Unread(_)));
        // A plane along the seam, in either order of the faces.
        let seam = 171.0f64;
        for seams in [[None; 2], [Some(seam), None]] {
            let at = Slot {
                seams,
                ..of(145.0, 330.0, true)
            };
            let along = if mirrored { -seam } else { seam }.to_radians();
            for turned in [false, true] {
                let mut link = slot(p, at);
                link.push(whole(p, v::<T>(0.0, -along.sin(), along.cos())));
                if turned {
                    link.reverse();
                }
                assert_eq!(read(p, link), TouchVerdict::Crossing, "{at:?}, {turned}");
            }
        }
    }
    let k = edges(4);
    let mut keys = slotmap::SlotMap::<crate::SurfaceKey, ()>::with_key();
    let [outer, inner, floor] = [keys.insert(()), keys.insert(()), keys.insert(())];
    let walls = crescent(p, 1.0, [k[0], k[1], k[2], k[3]])
        .into_iter()
        .zip([outer, outer, inner, inner, floor])
        .map(|(piece, key)| piece.on_carrier(key))
        .collect();
    let got = read(p, walls);
    assert!(matches!(got, TouchVerdict::Rest(_)), "a crescent: {got:?}");
}

#[test]
fn a_seam_reads_as_if_it_were_not_there_f64() {
    a_seam_reads_as_if_it_were_not_there::<f64>();
}

#[test]
fn a_seam_reads_as_if_it_were_not_there_interval() {
    a_seam_reads_as_if_it_were_not_there::<Interval>();
}

/// **Two seams that cut a whole turn leave one**: joined along the first,
/// the sheet's two ends are the second, which stays its bound, and a plane
/// across it is still a crossing. The rod's wall in two halves, and a block
/// standing on it over both seams, whose underside is the bore's. The rod's
/// wall runs on past that underside at both its ends, so the pair does not
/// read.
#[test]
fn two_seams_round_a_whole_turn_leave_one() {
    let p = Point3::<f64>::origin();
    let k = edges(5);
    let mut keys = slotmap::SlotMap::<crate::SurfaceKey, ()>::with_key();
    let key = keys.insert(());
    let (rod, bore) = rod_and_bore(p, 1.0);
    let ray = |deg: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        v::<f64>(0.0, 2.0 * c, 2.0 * s)
    };
    let arc = |edge, deg: f64| curve(edge, v(-deg.to_radians().sin().powi(2), 0.0, 0.0));
    let half = |a: (f64, EdgeKey), b: (f64, EdgeKey)| {
        let (dirs, ends) = ((ray(a.0), ray(b.0)), [arc(a.1, a.0), arc(b.1, b.0)]);
        corner_along(p, (rod.clone(), true), v(1.0, 0.0, 0.0), dirs, ends).on_carrier(key)
    };
    // The block's underside and its two sides, each facing away from it.
    let under = |edge, deg: f64| curve(edge, v(-deg.to_radians().cos().powi(2), 0.0, 0.0));
    let (near, far) = (
        (ray(50.0), under(k[2], 50.0)),
        (ray(130.0), under(k[3], 130.0)),
    );
    let up = (v::<f64>(2.0, 0.0, 0.0), line(k[4]));
    let side = |deg: f64, to: f64, a: (Vec3<f64>, Bound<f64>), b: (Vec3<f64>, Bound<f64>)| {
        let (s, c) = deg.to_radians().sin_cos();
        let n = v::<f64>(0.0, -s * to, c * to);
        corner_along(p, (plane(p, n), true), n, (a.0, b.0), [a.1, b.1])
    };
    let walls = || {
        let (dirs, ends) = ((far.0, near.0), [far.1, near.1]);
        vec![
            half((80.0, k[0]), (100.0, k[1])),
            half((100.0, k[1]), (80.0, k[0])),
            corner_along(p, (bore.clone(), false), v(-1.0, 0.0, 0.0), dirs, ends),
            side(130.0, 1.0, up, far),
            side(50.0, -1.0, near, up),
        ]
    };
    let link = Link::of_tangent(p, walls()).expect("a link");
    let joined = second_order::joined(&link, Reading::plain(band())).expect("a seam joined");
    assert_eq!(joined.cone.sectors.len(), 4, "one seam joined");
    let got = read(p, walls());
    assert!(matches!(got, TouchVerdict::Unread(_)), "{got:?}");
    let mut crossed = walls();
    crossed.push(whole(p, v(0.0, 0.3f64.cos(), 0.3f64.sin())));
    assert_eq!(read(p, crossed), TouchVerdict::Crossing);
}

/// **Only a seam that another sheet runs over is joined**
/// ([`second_order::joined`]), each condition alone: the rod's wall in two
/// from 20 to 160 degrees, cut at 90, and the bore's across it from 50 to
/// 130. Not joined: two edges on the seam's ray, with a sliver between them;
/// a carrier or a sense not shared; a spline; no sheet at the ray, or one
/// only beside it, or crossing it; and a sheet that ends on the seam by the
/// seam's own edge, on either side of it. One that ends there by another
/// edge joins them. The link's horns are kept. Red where any one is not
/// asked for.
#[test]
fn only_a_seam_that_a_sheet_runs_over_is_joined() {
    let p = Point3::<f64>::origin();
    let k = edges(8);
    let mut keys = slotmap::SlotMap::<crate::SurfaceKey, ()>::with_key();
    let [wall, other] = [keys.insert(()), keys.insert(())];
    let (rod, bore) = rod_and_bore(p, 1.0);
    let ray = |deg: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        v::<f64>(0.0, 2.0 * c, 2.0 * s)
    };
    let arc = |edge| curve(k[edge], v(-0.5, 0.0, 0.0));
    let x = v::<f64>(1.0, 0.0, 0.0);
    let part = |on: &geom::Surface<f64>, sense, (a, ea): (f64, usize), (b, eb): (f64, usize)| {
        let ends = [arc(ea), arc(eb)];
        corner_along(p, (on.clone(), sense), x, (ray(a), ray(b)), ends)
    };
    // About `−x`, so back from the greater angle.
    let under = |(a, ea): (f64, usize), (b, eb): (f64, usize)| {
        let wall = (bore.clone(), false);
        corner_along(p, wall, -x, (ray(b), ray(a)), [arc(eb), arc(ea)])
    };
    let first = || part(&rod, true, (20.0, 0), (90.0, 1)).on_carrier(wall);
    let second = || part(&rod, true, (90.0, 1), (160.0, 2)).on_carrier(wall);
    let over = || under((50.0, 3), (130.0, 4));
    let joined = |pieces| {
        let link = Link::of_tangent(p, pieces).expect("a link");
        second_order::joined(&link, Reading::plain(band()))
    };
    for (what, pieces) in [
        ("a seam run over", vec![first(), second(), over()]),
        ("listed the other way", vec![over(), second(), first()]),
        (
            "ended by its own edge below",
            vec![first(), second(), under((50.0, 3), (90.0, 4))],
        ),
        (
            "ended by its own edge above",
            vec![first(), second(), under((90.0, 3), (130.0, 4))],
        ),
    ] {
        let got = joined(pieces).expect(what);
        assert_eq!(got.cone.sectors.len(), 2, "{what}");
    }
    let spline = geom::test_support::unit_patch();
    let halves = |a, b| [a, b].map(|s: TangentPiece<f64>| s.on_carrier(wall));
    let [low, high] = halves(
        part(&spline, true, (20.0, 0), (90.0, 1)),
        part(&spline, true, (90.0, 1), (160.0, 2)),
    );
    let across = v::<f64>(1.0, 0.0, 1.0) * core::f64::consts::FRAC_1_SQRT_2;
    for (what, pieces) in [
        (
            "two edges on one ray",
            vec![
                first(),
                part(&rod, true, (90.0, 5), (160.0, 2)).on_carrier(wall),
                over(),
            ],
        ),
        (
            "two carriers",
            vec![
                first(),
                part(&rod, true, (90.0, 1), (160.0, 2)).on_carrier(other),
                over(),
            ],
        ),
        (
            "two senses",
            vec![
                first(),
                part(&rod, false, (90.0, 1), (160.0, 2)).on_carrier(wall),
                over(),
            ],
        ),
        ("a spline", vec![low, high, over()]),
        ("no sheet", vec![first(), second()]),
        (
            "a sheet beside the ray",
            vec![first(), second(), under((100.0, 3), (130.0, 4))],
        ),
        (
            "a sheet across the plane",
            vec![first(), second(), whole(p, across)],
        ),
        (
            "ended by the seam below",
            vec![first(), second(), over(), under((50.0, 3), (90.0, 1))],
        ),
        (
            "ended by the seam above",
            vec![first(), second(), over(), under((90.0, 1), (130.0, 4))],
        ),
    ] {
        assert!(joined(pieces).is_none(), "{what}");
    }
    let mut horned = vec![first(), second(), over()];
    horned.extend(thorn(p, [k[5], k[6], k[7]], |d| d));
    let got = joined(horned).expect("a seam beside a thorn");
    assert_eq!((got.cone.sectors.len(), got.horns.len()), (2, 3));
}

/// Two solids that touch at the point ([`two_corners`]; `gap::cut_of_corners`
/// says the same of a cut and changes with it), by where each one's curved
/// face runs, in degrees from `+y` toward `+z`.
#[derive(Clone, Copy, Debug)]
struct Corners {
    /// The rod's wall, over the material of the solid behind it.
    rod: [f64; 2],
    /// An edge between two faces of it, off its two ends.
    seam: Option<f64>,
    /// The bore's wall, under the material of the solid ahead of it.
    bore: [f64; 2],
    /// Every face turned over: what is left of the space about the two.
    hollow: bool,
    /// The bore's solid before the rod's.
    swapped: bool,
    walls: Walls,
}

/// What the two curved faces of [`Corners`] lie on, at `p` alike to second
/// order but for a bend both share.
#[derive(Clone, Copy, Debug)]
enum Walls {
    /// Cylinders of radius 1.
    Cylinders,
    /// Cones of half-angle 30°, their rulings the cylinders'.
    Cones,
    /// Tori at their outer equators, each bending by 1.5 across the
    /// cylinder's ruling and 0.5 along it.
    Tori,
}

/// **Two solids that touch at a corner of each**, one curved face on the
/// other's plane: behind `x = 0` the rod's wall (radius 1, axis `y`,
/// outward `+x`) and a plane wall down from each of its ends, ahead of it
/// the bore's (radius 1, axis `z`) and a plane wall up from each; or cones
/// or tori that stand the same way apart ([`Walls`]). At an
/// angle `t` the bore stands `sin² t − cos² t` over the rod, so the two
/// solids share a point near `p` exactly where both walls run at an angle
/// off the diagonals toward `±y`.
fn two_corners<T: Decide>(p: Point3<T>, at: Corners) -> Vec<TangentPiece<T>> {
    let k = edges(7);
    let key = {
        let mut keys = slotmap::SlotMap::<crate::SurfaceKey, ()>::with_key();
        keys.insert(())
    };
    let turn = if at.hollow { -1.0 } else { 1.0 };
    // The wall bending across the unit `axis`, square to `x`, its axis
    // behind `p`.
    let on = |axis: Vec3<T>| {
        let x = v::<T>(1.0, 0.0, 0.0);
        let tol = geom_core::Tol::witness();
        match at.walls {
            Walls::Cylinders => cylinder(p, axis, 1.0),
            Walls::Cones => {
                let alpha = core::f64::consts::FRAC_PI_6;
                let (s, c) = alpha.sin_cos();
                geom::Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(
                        p - axis * T::from_f64(c / s),
                        axis * T::from_f64(c) - x * T::from_f64(s),
                        axis.cross(x),
                    ),
                    geom::ConeSlope::fixture_half_angle(T::from_f64(alpha)),
                ))
            }
            Walls::Tori => geom::Surface::Torus {
                frame: geom::Frame::new(p - x * T::from_f64(2.0), axis.cross(x), x),
                ring: geom::RingTorus::fixture_at(4.0 / 3.0, 2.0 / 3.0, tol),
            },
        }
    };
    let (rod, bore) = (on(v(0.0, 1.0, 0.0)), on(v(0.0, 0.0, 1.0)));
    let solid = |wall: geom::Surface<T>, [a, b]: [f64; 2], out: f64, [ea, eb, el]: [EdgeKey; 3]| {
        let ray = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            v::<T>(0.0, 2.0 * c, 2.0 * s)
        };
        let bent = |edge, deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            let (across, along) = if out > 0.0 { (s, c) } else { (c, s) };
            let bend = match at.walls {
                Walls::Cylinders | Walls::Cones => across * across,
                Walls::Tori => 1.5 * across * across + 0.5 * along * along,
            };
            curve(edge, v(-bend, 0.0, 0.0))
        };
        // Away from the material, whose side of the plane is `-out·x`.
        let up = (v::<T>(-2.0 * out, 0.0, 0.0), line(el));
        // Counterclockwise about the outward normal of the solid, and the
        // other way about its complement's.
        let face = |wall, sense: bool, m: Vec3<T>, from: (Vec3<T>, Bound<T>), to| {
            let (from, to) = if at.hollow { (to, from) } else { (from, to) };
            let sense = sense != at.hollow;
            let m = m * T::from_f64(turn);
            corner_along(p, (wall, sense), m, (from.0, to.0), [from.1, to.1])
        };
        let (first, last) = ((ray(a), bent(ea, a)), (ray(b), bent(eb, b)));
        let side = |deg: f64, to: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            v::<T>(0.0, -s * to, c * to)
        };
        // About `+x` the fan runs from `a` to `b`; about `−x`, back.
        let (lo, hi) = (side(a, -1.0), side(b, 1.0));
        if out > 0.0 {
            let x = v(1.0, 0.0, 0.0);
            let mut faces = match at.seam {
                Some(s) => {
                    let cut = (ray(s), bent(k[6], s));
                    vec![
                        face(wall.clone(), true, x, first, cut).on_carrier(key),
                        face(wall, true, x, cut, last).on_carrier(key),
                    ]
                }
                None => vec![face(wall, true, x, first, last)],
            };
            faces.push(face(plane(p, lo), true, lo, up, first));
            faces.push(face(plane(p, hi), true, hi, last, up));
            faces
        } else {
            vec![
                face(wall, false, v(-1.0, 0.0, 0.0), last, first),
                face(plane(p, lo), true, lo, first, up),
                face(plane(p, hi), true, hi, up, last),
            ]
        }
    };
    let mut out = solid(rod, at.rod, 1.0, [k[0], k[1], k[2]]);
    let bore = solid(bore, at.bore, -1.0, [k[3], k[4], k[5]]);
    if at.swapped {
        out.splice(0..0, bore);
    } else {
        out.extend(bore);
    }
    out
}

/// **Two sides of a seam that wind past a whole turn are not joined**
/// ([`two_corners`]): the rod's wall winds 400 or 480 degrees, over itself,
/// and the bore's block stands on its seam and through it. No body is so,
/// and the link never rests. Joined, the wall would be the 40 or 120 degrees
/// left over, clear of the block, and rest. A whole turn less a little is
/// joined. Red where the two are joined whatever they add up to.
#[test]
fn two_sides_that_wind_past_a_turn_are_not_joined() {
    let p = Point3::<f64>::origin();
    let of = |rod, seam, bore| Corners {
        rod,
        seam: Some(seam),
        bore,
        hollow: false,
        swapped: false,
        walls: Walls::Cylinders,
    };
    let joined = |at| {
        let link = Link::of_tangent(p, two_corners(p, at)).expect("a link");
        second_order::joined(&link, Reading::plain(band())).is_some()
    };
    assert!(joined(of([0.0, 355.0], 200.0, [170.0, 300.0])));
    for at in [
        of([0.0, 400.0], 200.0, [170.0, 300.0]),
        of([0.0, 480.0], 240.0, [200.0, 300.0]),
        of([0.0, 480.0], 230.0, [200.0, 300.0]),
    ] {
        assert!(!joined(at), "{at:?}");
        let got = read(p, two_corners(p, at));
        assert!(!matches!(got, TouchVerdict::Rest(_)), "{at:?}: {got:?}");
        let left = [at.rod[0], at.rod[1] - 360.0];
        let left = Corners {
            rod: left,
            seam: None,
            ..at
        };
        let got = read(p, two_corners(p, left));
        assert!(matches!(got, TouchVerdict::Rest(_)), "{left:?}: {got:?}");
    }
}

/// **Random seams never change an answer** ([`slot`]): random mouths and
/// ends, above the rod's wall and below it, up to two seams on the rod and
/// one on the bore, each half the time on another edge's ray, and half the
/// time a plane across, a third of those along a seam. A pose and the same
/// pose without a seam are never a rest and a crossing, and few are read one
/// way and not the other. The answer is one whichever way the link lists its
/// faces. Red where a join loses a sheet, bounds it by the wrong edge, or
/// keeps the seam's ray in its fan.
#[test]
fn random_seams_never_change_an_answer() {
    let p = Point3::<f64>::origin();
    let mut rng = fuzz::start("link_seams");
    let mut unit = || rng.unit();
    let (mut rests, mut crossings, mut met, mut half_read) = (0, 0, 0, 0);
    for i in 0..fuzz::scaled(100) {
        let mouth = 50.0 + 120.0 * unit();
        let end = mouth + 5.0 + (395.0 - mouth) * unit();
        let plain = Slot {
            mouth,
            end,
            seams: [None; 2],
            bore_seam: None,
            below: unit() < 0.3,
            ruled: false,
            mirrored: unit() < 0.5,
        };
        let within = |x: f64, to: f64| 46.0 + (to - 47.0) * x;
        let first = if unit() < 0.5 {
            mouth
        } else {
            within(unit(), end)
        };
        let second = first + 1.0 + (end - first - 2.0) * unit();
        let on_bore = if unit() < 0.5 && first < mouth - 1.0 {
            first
        } else {
            within(unit(), mouth)
        };
        let at = Slot {
            seams: [
                (first < end - 2.0).then_some(first),
                (first < end - 2.0 && unit() < 0.5).then_some(second),
            ],
            bore_seam: (unit() < 0.5).then_some(on_bore),
            ..plain
        };
        // A corner this near half a turn may not be built at a coarse band.
        let rod = [Some(45.0), at.seams[0], at.seams[1], Some(end)];
        let edges = || rod.into_iter().flatten();
        if edges().any(|a| edges().any(|b| (b - a - 180.0).abs() < 0.05)) {
            continue;
        }
        met += usize::from(at.seams[0] == Some(mouth));
        let across = (unit() < 0.5).then(|| match at.seams[0] {
            Some(seam) if unit() < 0.3 => if at.mirrored { -seam } else { seam }.to_radians(),
            _ => unit() * core::f64::consts::PI,
        });
        let answer = |at, turned: bool| {
            let mut link = slot(p, at);
            link.extend(across.map(|a| whole(p, v(0.0, -a.sin(), a.cos()))));
            if turned {
                link.reverse();
            }
            read(p, link)
        };
        let (want, got) = (answer(plain, false), answer(at, false));
        let back = answer(at, true);
        assert_eq!(got, back, "{i}: {at:?}, {across:?}; {}", fuzz::replay());
        // A corner near half a turn, or a mouth near where the walls meet
        // again, may be too near the band to read whole and not in parts, or
        // in parts and not whole.
        match (&want, &got) {
            (TouchVerdict::Rest(_), TouchVerdict::Rest(_)) => rests += 1,
            (TouchVerdict::Crossing, TouchVerdict::Crossing) => crossings += 1,
            (TouchVerdict::Unread(_), TouchVerdict::Unread(_)) => {}
            (TouchVerdict::Unread(_), _) | (_, TouchVerdict::Unread(_)) => half_read += 1,
            _ => panic!(
                "{i}: {at:?}, {across:?}: {got:?}, not {want:?}; {}",
                fuzz::replay()
            ),
        }
    }
    assert!(
        rests > 5 && crossings > 5 && met > 5,
        "{rests} rests, {crossings} crossings, {met} seams along the arc"
    );
    // A corner near half a turn is in band only of a coarse band; a finer one
    // reads all that is not set aside above.
    let few = if Tol::witness().eps() > 1e-8 {
        2 + (rests + crossings) / 500
    } else {
        0
    };
    assert!(
        half_read <= few,
        "{half_read} read one way only, beside {rests} rests and {crossings} crossings"
    );
}

/// **Two sheets that each run on past the other's edge are one lune**, a
/// mouth on each ([`two_corners`]): it rests with the shared wedge the last
/// part of the rod's fan or its first, a sliver of space or, turned over,
/// of material, either solid first, a wall half a turn or more. A plane
/// through the shared wedge, or through what is left of either wall, is a
/// crossing. Two solids that share points never rest: the walls crossing
/// inside the wedge from its one end or its other, or the bore's below the
/// rod's all over it. Walls that share two wedges rest where both are clear,
/// and not where one is not. Red where a wedge is not found, or either sheet
/// is not cut in the remainder or is bounded there by its own edge and not
/// the other's.
fn a_mouth_on_each_sheet_is_a_lune<T: Decide>() {
    let p = apexes::<T>()[0];
    let through = |deg: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        whole(p, v::<T>(0.0, -s, c))
    };
    for (hollow, swapped) in [(false, false), (false, true), (true, false), (true, true)] {
        let of = |rod, bore| Corners {
            rod,
            seam: None,
            bore,
            hollow,
            swapped,
            walls: Walls::Cylinders,
        };
        for (rod, bore, within, past) in [
            ([-20.0, 100.0], [60.0, 205.0], 80.0, [20.0, 150.0]),
            ([-90.0, 90.0], [63.0, 243.0], 75.0, [10.0, 170.0]),
            ([80.0, 220.0], [0.0, 120.0], 100.0, [190.0, 30.0]),
            ([-130.0, 80.0], [50.0, 220.0], 65.0, [10.0, 170.0]),
            ([-110.0, 100.0], [60.0, 260.0], 90.0, [20.0, 150.0]),
        ] {
            let at = of(rod, bore);
            let got = read(p, two_corners(p, at));
            assert!(matches!(got, TouchVerdict::Rest(_)), "{at:?}: {got:?}");
            let link = Link::of_tangent(p, two_corners(p, at)).expect("a link");
            let pairs = second_order::lenses(&link, Reading::plain(band())).expect("read");
            assert_eq!(pairs.len(), 1, "{at:?}");
            // The edges of each solid's curved face.
            let edges_of = |k: usize| {
                let bounds = link.faces[k].tangent.and_then(|t| t.bounds);
                bounds.expect("a corner").map(|b| b.edge)
            };
            let [i, j] = pairs[0].pair;
            for (rest, [own, other]) in pairs[0].rest.iter().zip([[i, j], [j, i]]) {
                let ends = rest.face.tangent.and_then(|t| t.bounds).expect("cut");
                for of in [own, other].map(edges_of) {
                    let held = ends.iter().filter(|b| of.contains(&b.edge)).count();
                    assert_eq!(held, 1, "{at:?}: one end each solid's edge");
                }
            }
            for deg in [within, past[0], past[1]] {
                let mut link = two_corners(p, at);
                link.push(through(deg));
                let got = read(p, link);
                assert_eq!(got, TouchVerdict::Crossing, "{at:?}, a plane at {deg}");
            }
        }
        for (what, rod, bore) in [
            ("crossing at 135", [-20.0, 160.0], [60.0, 200.0]),
            ("crossing at 45", [-40.0, 70.0], [20.0, 200.0]),
            ("crossing twice", [-40.0, 150.0], [20.0, 200.0]),
            ("below all over", [-50.0, 35.0], [10.0, 200.0]),
            ("one of two wedges", [-150.0, 100.0], [60.0, 240.0]),
        ] {
            let at = of(rod, bore);
            let got = read(p, two_corners(p, at));
            assert!(!matches!(got, TouchVerdict::Rest(_)), "{what}: {got:?}");
        }
    }
}

#[test]
fn a_mouth_on_each_sheet_is_a_lune_f64() {
    a_mouth_on_each_sheet_is_a_lune::<f64>();
}

#[test]
fn a_mouth_on_each_sheet_is_a_lune_interval() {
    a_mouth_on_each_sheet_is_a_lune::<Interval>();
}

/// **A thorn beside a pair with a mouth on each sheet** ([`two_corners`]),
/// along the middle of its wedge, the last part of both fans or the first.
/// Where the pair is a void, the thorn that stands between its sheets rests,
/// and one with an edge on the upper sheet and the rest of it past that
/// crosses. Where it is a sliver, whose thorn would stand beside the pair,
/// it refuses in band: that is not read
/// (`work/censusread/a-ring-beside-a-pair-on-its-wedge-is-not-read.md`). In
/// the open beside the two solids it rests. Red where the wedge is read the
/// wrong way round.
fn a_thorn_beside_a_mouth_on_each_sheet_is_read_in_a_void_alone<T: Decide>() {
    let p = apexes::<T>()[0];
    let k = edges(10);
    let undecided = TouchVerdict::Unread(TouchUnread::InBand);
    let rests = |got: &TouchVerdict| matches!(got, TouchVerdict::Rest(_));
    for (rod, bore) in [
        ([-20.0, 100.0], [60.0, 205.0]),
        ([80.0, 220.0], [0.0, 120.0]),
    ] {
        for (hollow, swapped) in [(false, false), (false, true), (true, false), (true, true)] {
            let at = Corners {
                rod,
                seam: None,
                bore,
                hollow,
                swapped,
                walls: Walls::Cylinders,
            };
            let with = |thorn: Vec<TangentPiece<T>>| {
                let mut link = two_corners(p, at);
                link.extend(thorn);
                read(p, link)
            };
            // Along `+z`, inside the wedge, where the sheets bend by −1 and
            // by nothing.
            let past = with(thorn(p, [k[7], k[8], k[9]], |[a, b, c]| [b, c, a]));
            let between = with(gap::ring(p, &k[7..], (90.0, 0.0), &gap::about(-0.5), false));
            if hollow {
                assert_eq!(past, undecided, "{at:?}");
                assert_eq!(between, undecided, "{at:?}");
            } else {
                assert_eq!(past, TouchVerdict::Crossing, "{at:?}");
                assert!(rests(&between), "{at:?}: {between:?}");
                // Along `−z`, off both solids.
                let open = with(thorn(p, [k[7], k[8], k[9]], |[a, b, c]| [b, -c, -a]));
                assert!(rests(&open), "{at:?}: {open:?}");
            }
        }
    }
}

#[test]
fn a_thorn_beside_a_mouth_on_each_sheet_is_read_in_a_void_alone_f64() {
    a_thorn_beside_a_mouth_on_each_sheet_is_read_in_a_void_alone::<f64>();
}

#[test]
fn a_thorn_beside_a_mouth_on_each_sheet_is_read_in_a_void_alone_interval() {
    a_thorn_beside_a_mouth_on_each_sheet_is_read_in_a_void_alone::<Interval>();
}

/// **Random corners rest only where their solids share no point**
/// ([`two_corners`]), decided from the angles alone. Where neither wall
/// holds the other whole, a clear pair rests, over one wedge or two. The
/// walls are cylinders, cones or tori.
#[test]
fn random_corners_rest_only_apart() {
    let p = Point3::<f64>::origin();
    let mut rng = fuzz::start("link_two_corners");
    let mut unit = || rng.unit();
    let (mut clear, mut shared) = (0, 0);
    // Few draws are clear, so it draws on past its count until enough are.
    let count = fuzz::scaled(150);
    for i in 0..20 * count {
        if i >= count && clear > 3 && shared > 20 {
            break;
        }
        let mut run = || {
            let from = 360.0 * unit();
            [from, from + 10.0 + 300.0 * unit()]
        };
        let (rod, bore) = (run(), run());
        // The angles both walls run at, whole turns apart.
        let both: Vec<[f64; 2]> = [-360.0, 0.0, 360.0]
            .into_iter()
            .map(|w| [rod[0].max(bore[0] + w), rod[1].min(bore[1] + w)])
            .filter(|[a, b]| a < b)
            .collect();
        // No reading is near its edge: ends off each other, off half a turn
        // from each other, and off the diagonals, and no corner near half a
        // turn, which a coarse band may not build.
        let ends = [rod[0], rod[1], bore[0], bore[1]];
        let off = |x: f64, of: f64| (x / of - (x / of).round()).abs() * of;
        let near = |x: f64, of: f64| off(x, of) < 0.5;
        if (0..4)
            .any(|a| near(ends[a] - 45.0, 90.0) || (0..a).any(|b| near(ends[a] - ends[b], 180.0)))
            || [rod, bore].iter().any(|[a, b]| (b - a - 180.0).abs() < 1.5)
        {
            continue;
        }
        // The walls run toward `±y` of a diagonal somewhere in `[a, b]`.
        let low = |&[a, b]: &[f64; 2]| {
            let from = a.rem_euclid(180.0);
            !(45.0..135.0).contains(&from) || from + (b - a) > 135.0
        };
        let at = Corners {
            rod,
            seam: None,
            bore,
            hollow: unit() < 0.5,
            swapped: unit() < 0.5,
            walls: match (3.0 * unit()) as u32 {
                0 => Walls::Cylinders,
                1 => Walls::Cones,
                _ => Walls::Tori,
            },
        };
        let got = read(p, two_corners(p, at));
        if both.iter().any(low) {
            shared += 1;
            assert!(
                !matches!(got, TouchVerdict::Rest(_)),
                "{i}: {at:?} share a point; {}",
                fuzz::replay()
            );
            continue;
        }
        assert_ne!(
            got,
            TouchVerdict::Crossing,
            "{i}: {at:?}; {}",
            fuzz::replay()
        );
        // Each wedge from one's end to the other's.
        let part = |&[a, b]: &[f64; 2]| {
            let is = |x: f64, y: f64| near(x - y, 360.0);
            !(is(a, rod[0]) && is(b, rod[1]) || is(a, bore[0]) && is(b, bore[1]))
        };
        if !both.is_empty() && both.iter().all(part) {
            clear += 1;
            assert!(
                matches!(got, TouchVerdict::Rest(_)),
                "{i}: {at:?} is clear: {got:?}; {}",
                fuzz::replay()
            );
        }
    }
    assert!(
        clear > 3 && shared > 20,
        "{clear} clear, {shared} shared in {} draws; {}",
        20 * count,
        fuzz::replay()
    );
}

/// How [`ridge_end`] departs from the ridge that rests.
#[derive(Clone, Copy, PartialEq)]
enum Ridge {
    /// A cylinder wall of this radius bending up off the floor.
    Rests(f64),
    /// The wall of radius 1 bending down through the floor.
    Sunk,
    /// The wall's tip edge a curve, not a line.
    CurvedTip,
    /// The wall a ball's face, tangent to the floor at the point alone.
    Ball,
    /// The wall a cone's, its apex 3 back along the tip, of half-angle 30°.
    Cone,
    /// The floor a ball's whole tangent plane, not a planar face's.
    BallFloor,
    /// The ridge a hollow: its three faces turned over, the wall's
    /// outward normal the floor's.
    Hollow,
    /// The wall, of this radius, leaving the floor across the tip at this
    /// angle.
    Leaning(f64, f64),
    /// The floor a cylinder's whole tangent plane, the tip its ruling.
    CylinderFloor,
    /// The wall a ball's face and the tip its great circle in the plane
    /// wall: the ridge a ball's octant, on the floor at the point alone.
    BallTip,
}

/// **A ridge's end on a wall tangent to its floor**, about `p`: the floor
/// the whole plane `x = 0`, its material behind it; the ridge over it in
/// `y′ > 0`, `z′ > 0` (`y′`, `z′` the plane's `y`, `z` turned `turn`
/// about `x`), its tip the line edge along `+z′`, its plane wall
/// `y′ = 0`, its end cap `z′ = 0`, and its other wall a cylinder of axis
/// `z′` tangent to the floor along the tip, bending up off it across the
/// cap's arc edge along `+y′`. `how` varies it ([`Ridge`]).
fn ridge_end<T: Decide>(p: Point3<T>, turn: f64, how: Ridge) -> Vec<TangentPiece<T>> {
    let (s, c) = turn.sin_cos();
    let (x, y, z) = (v::<T>(1.0, 0.0, 0.0), v::<T>(0.0, c, s), v::<T>(0.0, -s, c));
    let two = T::from_f64(2.0);
    let k = edges(3);
    let (tip, arc, up) = (k[0], k[1], k[2]);
    let r = match how {
        Ridge::Rests(r) | Ridge::Leaning(_, r) => r,
        _ => 1.0,
    };
    // The wall's outward normal, and its arc edge's tangent, turned up
    // off the floor about the tip.
    let lean = match how {
        Ridge::Leaning(phi, _) => phi,
        _ => 0.0,
    };
    let (ls, lc) = lean.sin_cos();
    let (out, along) = (
        y * T::from_f64(ls) - x * T::from_f64(lc),
        y * T::from_f64(lc) + x * T::from_f64(ls),
    );
    let (wall, sense, bend): (geom::Surface<T>, bool, f64) = match how {
        Ridge::Sunk => (cylinder_behind(p, r, x, z), false, -1.0 / r),
        Ridge::Ball | Ridge::BallTip => (
            geom::Surface::Sphere {
                frame: geom::Frame::new(p + x * T::from_f64(r), z, -x),
                radius: geom::Radius::fixture_at(r, geom_core::Tol::witness()),
            },
            true,
            1.0 / r,
        ),
        Ridge::Cone => {
            let alpha = core::f64::consts::FRAC_PI_6;
            (
                geom::Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(
                        p - z * T::from_f64(3.0),
                        x * T::from_f64(alpha.sin()) + z * T::from_f64(alpha.cos()),
                        y,
                    ),
                    geom::ConeSlope::fixture_half_angle(T::from_f64(alpha)),
                )),
                true,
                1.0 / (3.0 * alpha.tan()),
            )
        }
        _ => (cylinder_behind(p, r, out, z), true, 1.0 / r),
    };
    let arc = Bound {
        edge: arc,
        line: false,
        circle: true,
        bend: Some(-out * T::from_f64(bend)),
    };
    let tip_of_wall = match how {
        Ridge::CurvedTip => curve(tip, Vec3::zero()),
        Ridge::BallTip => curve(tip, x * T::from_f64(1.0 / r)),
        _ => line(tip),
    };
    let tip_of_plane = if how == Ridge::BallTip {
        tip_of_wall
    } else {
        line(tip)
    };
    let floor = match how {
        Ridge::BallFloor => whole_on(
            p,
            geom::Surface::Sphere {
                frame: geom::Frame::new(p - x * two, z, x),
                radius: geom::Radius::fixture(two, geom_core::Tol::witness()),
            },
            x,
        ),
        Ridge::CylinderFloor => whole_on(p, cylinder_behind(p, 2.0, x, z), x),
        _ => whole(p, x),
    };
    if how == Ridge::Hollow {
        return vec![
            corner_along(p, (wall, false), x, (y * two, z * two), [arc, tip_of_wall]),
            floor,
            corner_along(
                p,
                (plane(p, z), true),
                z,
                (x * two, y * two),
                [line(up), arc],
            ),
            corner_along(
                p,
                (plane(p, y), true),
                y,
                (z * two, x * two),
                [line(tip), line(up)],
            ),
        ];
    }
    vec![
        corner_along(
            p,
            (wall, sense),
            out,
            (z * two, along * two),
            [tip_of_wall, arc],
        ),
        floor,
        corner_along(
            p,
            (plane(p, -z), true),
            -z,
            (along * two, x * two),
            [arc, line(up)],
        ),
        corner_along(
            p,
            (plane(p, -y), true),
            -y,
            (x * two, z * two),
            [line(up), tip_of_plane],
        ),
    ]
}

/// **A sheet on a planar face along a line is the void its bend
/// opens.** A ridge's end on a cylinder wall tangent to its floor
/// ([`ridge_end`]) rests, whichever way its tip is turned about the
/// floor's normal (the floor's fan need hold neither end of the wall's
/// wedge), and so does one on a cone's wall. The wall bending down through
/// the floor does not rest; nor does one whose bend the band does not
/// part from the floor at the arm (in band), though one twice the
/// escalation off rests. A plane holding the tip's ray inside it, which
/// the pair refuses, and one through the wedge's middle each cross the
/// floor. A wall whose tip is no
/// line, a ball's face, a ball's tangent plane for the floor, and a
/// hollow ridge whose wall faces as the floor does, a cylinder's tangent
/// plane for the floor (the tip its ruling) and a ball's octant on the
/// floor at the point alone (both ends mouths) are not read; a wall
/// leaving the floor across its tip, whatever its bend, is no such pair,
/// and rests at first order. A plane in band of the tip's ray refuses in
/// band. Red where the pair is not found off the floor's own rays, the
/// floor is not cut along the wall's edges, a sunk wall or one in band
/// passes, a sheet through the tip's ray is not looked for, or a face
/// that is not developable or a floor that is no plane is read.
fn a_sheet_on_a_planar_face_along_a_line_is_the_void_its_bend_opens<T: Decide>(interval: bool) {
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    let in_band = TouchVerdict::Unread(TouchUnread::InBand);
    let e = band().escalate();
    for (at, p) in apexes::<T>().into_iter().enumerate() {
        // A kilometre off on `Interval` at the finest band, a turned
        // link's own rays read in band of its own planes
        // (`work/censusread/a-turned-link-a-kilometre-off-reads-its-own-rays-in-band-on-interval.md`).
        // Taken only by the readings that reach that leg: a turned ridge
        // that rests, and the four refusals named below.
        let fine = interval && at == 1 && Tol::witness().eps() <= test_utils::least_eps();
        let turned_in_band = |got: &TouchVerdict, turn: f64| fine && turn != 0.0 && *got == in_band;
        for turn in [0.0, 0.3, 2.0, 5.0] {
            for (what, how) in [
                ("a cylinder", Ridge::Rests(1.0)),
                ("a cone", Ridge::Cone),
                (
                    "a wall leaving the floor across its tip",
                    Ridge::Leaning(0.4, 1.0),
                ),
                // Its bend at the arm, 0.5, under its rise off the floor there.
                (
                    "a wall of radius 4 leaving the floor across its tip",
                    Ridge::Leaning(0.4, 4.0),
                ),
            ] {
                let got = read(p, ridge_end(p, turn, how));
                assert!(
                    matches!(got, TouchVerdict::Rest(_)) || turned_in_band(&got, turn),
                    "a ridge's end on {what} turned {turn} at {p:?}: {got:?}"
                );
            }
            for (what, how) in [
                ("a sunk wall", Ridge::Sunk),
                ("a curved tip", Ridge::CurvedTip),
                ("a ball's face", Ridge::Ball),
            ] {
                assert_eq!(
                    read(p, ridge_end(p, turn, how)),
                    unread,
                    "{what} turned {turn} at {p:?}"
                );
            }
            for (what, how) in [
                ("a ball's tangent plane for the floor", Ridge::BallFloor),
                (
                    "a hollow ridge, its wall facing as the floor does",
                    Ridge::Hollow,
                ),
                (
                    "a cylinder's tangent plane for the floor",
                    Ridge::CylinderFloor,
                ),
                (
                    "a ball's octant on the floor at the point alone",
                    Ridge::BallTip,
                ),
            ] {
                let got = read(p, ridge_end(p, turn, how));
                assert!(
                    got == unread || turned_in_band(&got, turn),
                    "{what} turned {turn} at {p:?}: {got:?}"
                );
            }
        }
        // The arm is 2: the wall's bend `2/r` off the floor there.
        // Unturned, twice the escalation rests on every leg.
        for (turn, frac, rests) in [
            (0.0, 0.5, false),
            (0.0, 2.0, true),
            (0.3, 0.5, false),
            (0.3, 2.0, true),
        ] {
            let got = read(p, ridge_end(p, turn, Ridge::Rests(2.0 / (frac * e))));
            if rests {
                assert!(
                    matches!(got, TouchVerdict::Rest(_)) || turned_in_band(&got, turn),
                    "a bend {frac} of the escalation turned {turn} at {p:?}: {got:?}"
                );
            } else {
                assert_eq!(
                    got, in_band,
                    "a bend {frac} of the escalation turned {turn} at {p:?}"
                );
            }
        }
        let (s, c) = 0.3f64.sin_cos();
        let (y, z) = (v::<T>(0.0, c, s), v::<T>(0.0, -s, c));
        let mut held = ridge_end(p, 0.3, Ridge::Rests(1.0));
        held.push(whole(
            p,
            (v::<T>(1.0, 0.0, 0.0) + y) * T::from_f64(core::f64::consts::FRAC_1_SQRT_2),
        ));
        assert_eq!(
            read(p, held),
            TouchVerdict::Crossing,
            "a plane holding the tip's ray at {p:?}"
        );
        // The same plane leaning so the tip's ray, at the arm 2, stands
        // half the escalation off it.
        let mut near = ridge_end(p, 0.3, Ridge::Rests(1.0));
        near.push(whole(
            p,
            (v::<T>(1.0, 0.0, 0.0) + y + z * T::from_f64(0.25 * e * core::f64::consts::SQRT_2))
                .normalize(),
        ));
        assert_eq!(
            read(p, near),
            in_band,
            "a plane in band of the tip's ray at {p:?}"
        );
        let mut cut = ridge_end(p, 0.3, Ridge::Rests(1.0));
        cut.push(whole(
            p,
            (y - z) * T::from_f64(core::f64::consts::FRAC_1_SQRT_2),
        ));
        assert_eq!(
            read(p, cut),
            TouchVerdict::Crossing,
            "a plane through the wedge's middle at {p:?}"
        );
    }
}

#[test]
fn a_sheet_on_a_planar_face_along_a_line_is_the_void_its_bend_opens_f64() {
    a_sheet_on_a_planar_face_along_a_line_is_the_void_its_bend_opens::<f64>(false);
}

#[test]
fn a_sheet_on_a_planar_face_along_a_line_is_the_void_its_bend_opens_interval() {
    a_sheet_on_a_planar_face_along_a_line_is_the_void_its_bend_opens::<Interval>(true);
}

/// `(x, y, z)` as a vector, unturned.
fn raw<T: Real>(x: f64, y: f64, z: f64) -> Vec3<T> {
    Vec3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z))
}

/// **A tacnode at a curved pinch**: the torus `R = 2`, `r = 1` at meridian
/// angle 120° through `p`, and the cylinder through `p` of radius `1/k₁`
/// (`k₁` the torus's curvature along its parallel there) about the line
/// along the meridian's tangent through the parallel's centre of
/// curvature. They are tangent at `p` and their form's kernel is the
/// parallel's direction `e_p`: by mirror symmetry the polar value on
/// `e_p` and the meridian's tangent `t_m` is zero, and the cylinder
/// stands `½` behind the torus along `t_m`. At third order they meet in
/// two curves tangent to `e_p`, `y = 0.19x²` and `y = 0.58x²`. Read as a
/// void lune pinched by the first along `−e_p` and capped along `t_m` by
/// a floor square to `e_p` facing `floor`.
fn tacnode<T: Decide>(
    p: Point3<T>,
    floor: f64,
    senses: (bool, bool),
    k: [EdgeKey; 3],
) -> Vec<TangentPiece<T>> {
    let (rr, r) = (2.0, 1.0);
    let a = 120f64.to_radians();
    let n = raw::<T>(a.cos(), 0.0, a.sin());
    let ep = raw::<T>(0.0, 1.0, 0.0);
    let tm = raw::<T>(-a.sin(), 0.0, a.cos());
    let torus = geom::Surface::Torus {
        frame: geom::Frame::new(
            p - raw::<T>(rr + r * a.cos(), 0.0, r * a.sin()),
            raw(0.0, 0.0, 1.0),
            raw(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture_at(rr, r, geom_core::Tol::witness()),
    };
    let k1 = a.cos() / (rr + r * a.cos());
    let cylinder = geom::Surface::Cylinder {
        frame: geom::Frame::new(p - n * T::from_f64(1.0 / k1), tm, n),
        radius: geom::Radius::fixture_at((1.0 / k1).abs(), geom_core::Tol::witness()),
    };
    let pinch = curve(k[0], n * T::from_f64(k1) + tm * T::from_f64(0.385));
    let arc = curve(k[1], -n);
    let rim = line::<T>(k[2]);
    let (u1, z) = (tm * T::from_f64(2.0), ep * T::from_f64(-2.0));
    let m = ep * T::from_f64(-floor);
    let ends = if floor > 0.0 { [rim, arc] } else { [arc, rim] };
    vec![
        corner_along(p, (torus, senses.0), n, (u1, z), [arc, pinch]),
        corner_along(p, (cylinder, senses.1), -n, (z, u1), [pinch, rim]),
        corner_along(p, (plane(p, m), true), m, (u1, u1), ends),
    ]
}

/// **A curved pinch whose polar value reads zero is not read**: the torus
/// and the cylinder of [`tacnode`] cross inside the wedge at third order,
/// along a second curve tangent to the pinch's, and the lune they make is
/// not read under any face sense or floor. Two developable faces pinched
/// on one line are tangent along all of it, and their lune, its polar
/// value zero too, rests ([`lune`]). Red where a zero polar value is taken
/// beside a curved pinch, or refused beside a straight one.
fn a_curved_pinch_whose_polar_value_reads_zero_is_not_read<T: Decide>() {
    for p in apexes::<T>() {
        let k = edges(3);
        let k = [k[0], k[1], k[2]];
        for floor in [1.0, -1.0] {
            for senses in [(true, true), (true, false), (false, true), (false, false)] {
                let got = read(p, tacnode(p, floor, senses, k));
                assert!(
                    !matches!(got, TouchVerdict::Rest(_)),
                    "a tacnode at {p:?}, floor {floor}, senses {senses:?}: {got:?}"
                );
            }
        }
        let got = read(p, lune(p, [1.0, 2.0], 1.0, true, k));
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "a lune pinched on a line at {p:?}: {got:?}"
        );
    }
}

#[test]
fn a_curved_pinch_whose_polar_value_reads_zero_is_not_read_f64() {
    a_curved_pinch_whose_polar_value_reads_zero_is_not_read::<f64>();
}

#[test]
fn a_curved_pinch_whose_polar_value_reads_zero_is_not_read_interval() {
    a_curved_pinch_whose_polar_value_reads_zero_is_not_read::<Interval>();
}

/// **A narrow lens is read by its middle's gap**: the rod of curvature
/// `kr` along `z` and the bore of curvature `kb = 100·kr` along `y`,
/// pinched on `tan ψ = √(kr/kb)` either side of `z`, their rays √2 long
/// (`l²/2 = 1`). The gap at the middle is `kr`, the form's polar value on
/// the two bounds `2kr·cos²ψ`, nearly twice it. With the middle's gap at
/// 0.55, 0.7 and 0.9 of the escalation the lens refuses in band; at 1.2
/// it rests. Red where the polar value is read raw, not as the gap it
/// makes at the middle.
fn a_narrow_lens_is_read_by_its_middles_gap<T: Decide>() {
    let e = band().escalate();
    for p in apexes::<T>() {
        for (frac, rests) in [(0.55, false), (0.7, false), (0.9, false), (1.2, true)] {
            let kr = frac * e;
            let kb = 100.0 * kr;
            let psi = (kr / kb).sqrt().atan();
            let s2 = core::f64::consts::SQRT_2;
            let d0 = v::<T>(0.0, -s2 * psi.sin(), s2 * psi.cos());
            let d1 = v::<T>(0.0, s2 * psi.sin(), s2 * psi.cos());
            let k = edges(2);
            let pieces: Vec<_> = lens(
                p,
                rod_and_bore_of(p, 1.0 / kr, 1.0 / kb),
                (d1, d0),
                [k[0], k[1]],
            )
            .into();
            let got = read(p, pieces);
            if rests {
                assert!(
                    matches!(got, TouchVerdict::Rest(_)),
                    "a narrow lens past the escalation at {p:?}: {got:?}"
                );
            } else {
                assert_eq!(
                    got,
                    TouchVerdict::Unread(TouchUnread::InBand),
                    "a narrow lens {frac} of the escalation at {p:?}"
                );
            }
        }
    }
}

#[test]
fn a_narrow_lens_is_read_by_its_middles_gap_f64() {
    a_narrow_lens_is_read_by_its_middles_gap::<f64>();
}

#[test]
fn a_narrow_lens_is_read_by_its_middles_gap_interval() {
    a_narrow_lens_is_read_by_its_middles_gap::<Interval>();
}
