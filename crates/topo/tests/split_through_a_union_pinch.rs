//! **A split through a union's pinch fuses its cones on a side whose
//! section joins them.**
//!
//! The L-prism ∪ the tilted cube pinches at the L's reflex corner
//! (1, 1, 1): two vertices on one point key, one per cone. The plane
//! x = 1 passes through the corner and between the cones, and on the
//! side x ≥ 1 the material joins them there: each of the section's two
//! corners at the point (the prism's quadrant and the cube's half-plane)
//! runs from a germ of one cone to a germ of the other. Each side keeps
//! one vertex at the corner, measures at its closed form, and passes
//! tier 3 and tier 3′, either way up.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{finished, split_plane};
use geom_core::{Point3, Tol, Vec3};
use topo::{
    AtRestBody, BooleanBody, SplitPart, split, validate_geometric, validate_pseudomanifold,
};

fn t() -> Tol {
    Tol::witness()
}

/// The L's reflex top corner, where the cube's bottom face meets it.
pub(crate) const PINCH_AT: [f64; 3] = [1.0, 1.0, 1.0];

/// The normal of the cube's bottom face, unnormalised.
pub(crate) const CUBE_NORMAL: [f64; 3] = [1.0, 1.3, 0.7];

pub(crate) fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = v.iter().map(|c| c * c).sum::<f64>().sqrt();
    v.map(|c| c / n)
}

pub(crate) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The cube's frame: its bottom face's normal `m`, and `u` (the tilt of
/// +z into that face) and `w = m × u` spanning it.
pub(crate) fn cube_frame() -> [[f64; 3]; 3] {
    frame_along(CUBE_NORMAL)
}

/// [`cube_frame`] for the bottom face's normal `normal`.
fn frame_along(normal: [f64; 3]) -> [[f64; 3]; 3] {
    let m = unit(normal);
    let u = unit([-m[2] * m[0], -m[2] * m[1], 1.0 - m[2] * m[2]]);
    [m, u, cross(m, u)]
}

/// The prism over the L, a unit tall.
pub(crate) fn ell() -> AtRestBody<f64> {
    let prism = common::prism::<f64>(
        &[
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ],
        1.0,
        t(),
    );
    finished("the prism", prism.body, t())
}

/// The cube of side 4 whose bottom face lies on the plane through
/// [`PINCH_AT`] with normal [`CUBE_NORMAL`], on its side, centred on the
/// corner there.
pub(crate) fn cube() -> AtRestBody<f64> {
    cube_on(cube_frame())
}

/// [`cube`] on the frame `[m, u, w]`.
fn cube_on([m, u, w]: [[f64; 3]; 3]) -> AtRestBody<f64> {
    let v = PINCH_AT;
    let body = common::mapped_cube::<f64>(
        move |x, y, z| {
            let (a, b, c) = (4.0 * (x - 0.5), 4.0 * (y - 0.5), 4.0 * z);
            Point3::new(
                v[0] + a * u[0] + b * w[0] + c * m[0],
                v[1] + a * u[1] + b * w[1] + c * m[1],
                v[2] + a * u[2] + b * w[2] + c * m[2],
            )
        },
        t(),
    );
    finished("the cube", body, t())
}

/// A halfspace `n · x ≤ c`.
pub(crate) type Half = ([f64; 3], f64);

/// The box `[lo, hi]` as halfspaces.
pub(crate) fn box_halves(lo: [f64; 3], hi: [f64; 3]) -> Vec<Half> {
    (0..3)
        .flat_map(|i| {
            let mut e = [0.0; 3];
            e[i] = 1.0;
            [(e, hi[i]), (e.map(|c| -c), -lo[i])]
        })
        .collect()
}

/// The cube as halfspaces.
pub(crate) fn cube_halves() -> Vec<Half> {
    let [m, u, w] = cube_frame();
    let at = |d: [f64; 3]| dot(d, PINCH_AT);
    let neg = |d: [f64; 3]| d.map(|c| -c);
    vec![
        (neg(m), -at(m)),
        (m, at(m) + 4.0),
        (u, at(u) + 2.0),
        (neg(u), 2.0 - at(u)),
        (w, at(w) + 2.0),
        (neg(w), 2.0 - at(w)),
    ]
}

/// The volume of the bounded convex polytope `halves` cut out, by the
/// divergence theorem over its faces: each face's polygon is the
/// polytope's vertices on its plane, taken round their centroid.
pub(crate) fn convex_volume(halves: &[Half]) -> f64 {
    // A plane listed twice bounds one face, counted once.
    let mut planes: Vec<Half> = Vec::new();
    for &(n, c) in halves {
        let k = dot(n, n).sqrt();
        let (n, c) = (n.map(|x| x / k), c / k);
        if !planes
            .iter()
            .any(|&(m, d)| (0..3).all(|r| (m[r] - n[r]).abs() < 1e-12) && (d - c).abs() < 1e-12)
        {
            planes.push((n, c));
        }
    }
    let halves = &planes[..];
    let inside = |p: [f64; 3]| halves.iter().all(|&(n, c)| dot(n, p) <= c + 1e-9);
    let mut points: Vec<[f64; 3]> = Vec::new();
    for i in 0..halves.len() {
        for j in i + 1..halves.len() {
            for k in j + 1..halves.len() {
                let (a, b, c) = (halves[i], halves[j], halves[k]);
                let det = dot(a.0, cross(b.0, c.0));
                if det.abs() < 1e-12 {
                    continue;
                }
                let (bc, ca, ab) = (cross(b.0, c.0), cross(c.0, a.0), cross(a.0, b.0));
                let p = [0, 1, 2].map(|q| (a.1 * bc[q] + b.1 * ca[q] + c.1 * ab[q]) / det);
                let known = points
                    .iter()
                    .any(|&q| (0..3).all(|r| (p[r] - q[r]).abs() < 1e-9));
                if inside(p) && !known {
                    points.push(p);
                }
            }
        }
    }
    let mut volume = 0.0;
    for &(n, c) in halves {
        let on: Vec<[f64; 3]> = points
            .iter()
            .copied()
            .filter(|&p| (dot(n, p) - c).abs() < 1e-9)
            .collect();
        if on.len() < 3 {
            continue;
        }
        let g = [0, 1, 2].map(|r| on.iter().map(|p| p[r]).sum::<f64>() / on.len() as f64);
        let nn = unit(n);
        let e = unit([0, 1, 2].map(|r| on[0][r] - g[r]));
        let f = cross(nn, e);
        let mut ring: Vec<(f64, [f64; 3])> = on
            .iter()
            .map(|&p| {
                let d = [0, 1, 2].map(|r| p[r] - g[r]);
                (dot(d, f).atan2(dot(d, e)), p)
            })
            .collect();
        ring.sort_by(|x, y| x.0.total_cmp(&y.0));
        let area: f64 = (0..ring.len())
            .map(|i| dot(nn, cross(ring[i].1, ring[(i + 1) % ring.len()].1)))
            .sum::<f64>()
            / 2.0;
        volume += c / dot(n, n).sqrt() * area / 3.0;
    }
    volume
}

/// The union's volume on each side of x = 1, `[x ≥ 1, x ≤ 1]`: the L
/// is the boxes `[0, 2] × [0, 1]` and `[0, 1] × [1, 2]`, which meet on
/// a face, so each side is the prism's part plus the cube's less their
/// overlap, every term a convex polytope.
fn halves_volumes() -> [f64; 2] {
    let boxes = [
        box_halves([0.0, 0.0, 0.0], [2.0, 1.0, 1.0]),
        box_halves([0.0, 1.0, 0.0], [1.0, 2.0, 1.0]),
    ];
    let cube = cube_halves();
    [([-1.0, 0.0, 0.0], -1.0), ([1.0, 0.0, 0.0], 1.0)].map(|cut: Half| {
        let with = |parts: &[&[Half]]| {
            let mut all = vec![cut];
            for p in parts {
                all.extend_from_slice(p);
            }
            convex_volume(&all)
        };
        boxes
            .iter()
            .map(|b| with(&[b]) - with(&[b, &cube]))
            .sum::<f64>()
            + with(&[&cube])
    })
}

/// The edges at [`PINCH_AT`] of [`wedge`], each inside the gap the L's
/// reflex notch leaves under the cube's bottom face (x, y > 1, z < 1,
/// below the face), in a right-handed order.
pub(crate) const WEDGE: [[f64; 3]; 3] = [[0.1, 0.1, -1.0], [0.1, 1.0, -2.5], [1.0, 0.1, -2.0]];

/// The parallelepiped on [`WEDGE`]'s edges scaled by 0.3 from the
/// corner: it touches the union only there, a third cone.
pub(crate) fn wedge() -> AtRestBody<f64> {
    let body = common::mapped_cube::<f64>(
        |x, y, z| {
            let q = [0, 1, 2]
                .map(|i| PINCH_AT[i] + 0.3 * (x * WEDGE[0][i] + y * WEDGE[1][i] + z * WEDGE[2][i]));
            Point3::new(q[0], q[1], q[2])
        },
        t(),
    );
    finished("the wedge", body, t())
}

fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> BooleanBody<f64> {
    match topo::union(a, b, t()) {
        Ok(topo::BooleanResult::Body(b)) => b,
        other => panic!("the union builds: {other:?}"),
    }
}

/// The union split by x = 1 either way up, with and without the wedge
/// as a third cone: each side at its closed form, its vertices at the
/// corner (the cones it keeps apart there), tier 3, and tier 3′ against
/// the union's records carried through the split, a record of a fused
/// cone's vertex landing on the vertex that survives it.
#[test]
fn a_split_through_a_union_pinch_fuses_its_cones_on_the_side_that_joins_them() {
    let two = united(&ell(), &cube());
    let three = united(&two.body, &wedge());
    let at_corner = |b: &AtRestBody<f64>| {
        b.vertex_points()
            .filter(|(_, p)| [p.x, p.y, p.z] == PINCH_AT)
            .count()
    };
    let [beyond, short] = halves_volumes();
    let wedge_volume = 0.027 * dot(WEDGE[0], cross(WEDGE[1], WEDGE[2]));
    // (what, the union, its cones, [x ≥ 1, x ≤ 1] as (volume, cones)).
    let cases = [
        ("two cones", &two, 2, [(beyond, 1), (short, 1)]),
        (
            "three cones",
            &three,
            3,
            [(beyond + wedge_volume, 2), (short, 1)],
        ),
    ];
    for (union, u, cones, sides) in cases {
        assert_eq!(at_corner(&u.body), cones, "{union}: one vertex per cone");
        for up in [true, false] {
            let s = if up { 1.0 } else { -1.0 };
            let plane = split_plane(Point3::new(1.0, 0.0, 0.0), Vec3::new(s, 0.0, 0.0), t());
            let r = split(&u.body, &plane, t()).unwrap_or_else(|e| {
                panic!("{union}, up {up}: refused, or its records do not carry: {e:?}")
            });
            let parts = if up {
                [&r.above, &r.below]
            } else {
                [&r.below, &r.above]
            };
            for (part, (want, vertices), what) in parts
                .into_iter()
                .zip(sides)
                .zip(["x ≥ 1", "x ≤ 1"])
                .map(|((p, s), w)| (p, s, w))
            {
                let what = format!(
                    "{union}, {what}, the normal {}",
                    if up { "+x" } else { "−x" }
                );
                let SplitPart::Body(b) = part else {
                    panic!("{what}: empty");
                };
                let v = topo::test_support::pinned_volume("the side", b, t()).volume;
                assert!(
                    (v - want).abs() < 1e-9 * want + t().eps(),
                    "{what}: volume {v}, closed form {want}"
                );
                assert_eq!(at_corner(b), vertices, "{what}: vertices at the corner");
                assert_eq!(validate_geometric(b, t()), Ok(()), "{what}: tier 3");
                assert_eq!(
                    validate_pseudomanifold(b, b.records(), t()),
                    Ok(()),
                    "{what}: tier 3′"
                );
            }
        }
    }
}

/// **Each piece of the section face that the fusion divides keeps the holes
/// that lie in it.** The two-cone union with a void across x = 1 in the
/// prism, in the cube and in both, split there either way up: the section of
/// `x ≥ 1` is the prism's square and the cube's quadrilateral, and the void's
/// opening is a hole of the one that it lies in. Each side at its closed
/// form, tier 3.
///
/// Red where the fusion leaves every ring on the piece that keeps the face's
/// key: the void on the other side of the chord refuses `RingOutsideOuter`.
#[test]
fn a_hole_of_the_section_goes_to_the_piece_it_lies_in() {
    let two = united(&ell(), &cube()).body;
    // `(y, z)` of each void, and its area; each runs over x from 0.7 to 1.3.
    let in_prism = ((0.3, 0.6), (0.3, 0.6));
    let in_cube = ((1.8, 2.1), (1.2, 1.5));
    let [beyond, short] = halves_volumes();
    for (label, voids) in [
        ("in the prism", &[in_prism][..]),
        ("in the cube", &[in_cube]),
        ("in both", &[in_prism, in_cube]),
    ] {
        let body = voids.iter().fold(two.clone(), |body, &(y, z)| {
            let void = common::brick::<f64>((0.7, 1.3), y, z, t());
            match topo::subtract(&body, &finished("the void", void, t()), t()) {
                Ok(topo::BooleanResult::Body(b)) => b.body,
                other => panic!("a void {label}: {other:?}"),
            }
        });
        let taken = 0.3 * 0.3 * 0.3 * voids.len() as f64;
        for up in [1.0, -1.0] {
            let what = format!("voids {label}, the normal {up:+}x");
            let plane = split_plane(Point3::new(1.0, 0.0, 0.0), Vec3::new(up, 0.0, 0.0), t());
            let r = split(&body, &plane, t()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let parts = if up > 0.0 {
                [&r.above, &r.below]
            } else {
                [&r.below, &r.above]
            };
            for ((part, want), side) in parts.into_iter().zip([beyond, short]).zip(["≥", "≤"]) {
                let SplitPart::Body(b) = part else {
                    panic!("{what}: x {side} 1 is empty");
                };
                let v = topo::test_support::pinned_volume("the side", b, t()).volume;
                let want = want - taken;
                assert!(
                    (v - want).abs() < 1e-9 * want + t().eps(),
                    "{what}, x {side} 1: volume {v}, closed form {want}"
                );
                assert_eq!(validate_geometric(b, t()), Ok(()), "{what}, x {side} 1");
            }
        }
    }
}

/// A box, by its range along each axis.
type Ranges = [(f64, f64); 3];

/// The two-cone union with `bars` joined on and `voids` cut out of it.
struct Joined {
    label: &'static str,
    bars: &'static [Ranges],
    voids: &'static [Ranges],
}

/// Round the pinch in `y`, above the prism's leg and below the cube: it
/// closes the gap that the L's notch leaves.
const BESIDE: Ranges = [(0.5, 1.5), (0.8, 1.8), (0.1, 0.3)];
/// Round the pinch in `z`: it closes the gap over the prism.
const OVER: Ranges = [(0.5, 1.5), (0.1, 0.3), (0.8, 2.6)];
const IN_PRISM: Ranges = [(0.7, 1.3), (0.3, 0.6), (0.3, 0.6)];
const IN_CUBE: Ranges = [(0.7, 1.3), (1.8, 2.1), (1.2, 1.5)];
/// A frame clear of the cube all round it, and a link from it to the prism.
const FRAME: [Ranges; 5] = [
    [(0.5, 1.5), (-3.0, -2.5), (-4.0, 7.0)],
    [(0.5, 1.5), (7.0, 7.5), (-4.0, 7.0)],
    [(0.5, 1.5), (-3.0, 7.5), (-4.0, -3.5)],
    [(0.5, 1.5), (-3.0, 7.5), (6.5, 7.0)],
    [(0.5, 1.5), (-2.7, 0.5), (0.1, 0.3)],
];

impl Joined {
    fn body(&self) -> AtRestBody<f64> {
        let brick =
            |[x, y, z]: Ranges| finished(self.label, common::brick::<f64>(x, y, z, t()), t());
        let bars = (self.bars.iter()).fold(united(&ell(), &cube()).body, |body, &bar| {
            united(&body, &brick(bar)).body
        });
        (self.voids.iter()).fold(bars, |body, &void| {
            match topo::subtract(&body, &brick(void), t()) {
                Ok(topo::BooleanResult::Body(b)) => b.body,
                other => panic!("{}: the void {void:?}: {other:?}", self.label),
            }
        })
    }

    /// Its volume within `cut`: that of a union of convex pieces, by
    /// inclusion and exclusion, less the voids'.
    fn volume_within(&self, cut: &[Half]) -> f64 {
        /// `sign` times the volume of `held`, less what each of `rest` takes
        /// of it in turn.
        fn more(held: &[Half], rest: &[Vec<Half>], sign: f64) -> f64 {
            let mut total = 0.0;
            for (i, piece) in rest.iter().enumerate() {
                let both = [held, piece].concat();
                let volume = convex_volume(&both);
                if volume > 0.0 {
                    total += sign * volume + more(&both, &rest[i + 1..], -sign);
                }
            }
            total
        }
        let halves = |&r: &Ranges| box_halves(r.map(|(lo, _)| lo), r.map(|(_, hi)| hi));
        let mut pieces = vec![
            box_halves([0.0, 0.0, 0.0], [2.0, 1.0, 1.0]),
            box_halves([0.0, 1.0, 0.0], [1.0, 2.0, 1.0]),
            cube_halves(),
        ];
        pieces.extend(self.bars.iter().map(halves));
        let void = |r| convex_volume(&[cut, &halves(r)].concat());
        more(cut, &pieces, 1.0) - self.voids.iter().map(void).sum::<f64>()
    }

    /// Its volume on each side of x = 1, `[x ≥ 1, x ≤ 1]`.
    fn volumes(&self) -> [f64; 2] {
        [([-1.0, 0.0, 0.0], -1.0), ([1.0, 0.0, 0.0], 1.0)].map(|cut| self.volume_within(&[cut]))
    }
}

/// Splits `joined` by x = 1, either way up, as it stands, turned out of the
/// axes, and mirrored. Each side has its closed-form volume, one vertex at
/// the corner, and passes tier 3 and tier 3′ on its own records.
fn splits_whole(joined: &Joined) {
    let (body, volumes) = (joined.body(), joined.volumes());
    let turn = geom_core::RigidMotion::rotation_about_normalized_axis(
        Point3::new(0.4, -0.3, 0.2),
        Vec3::new(0.3, -0.8, 0.5),
        0.7,
    )
    .unwrap();
    let mirror =
        topo::Reflection::across(Point3::new(0.2, 0.1, 0.0), Vec3::new(0.48, 0.6, 0.64), t())
            .unwrap();
    let poses = [
        (
            "as it stands",
            topo::Isometry::Proper(geom_core::RigidMotion::identity()),
        ),
        ("turned", topo::Isometry::Proper(turn)),
        ("mirrored", topo::Isometry::Improper(mirror)),
    ];
    let mut wrong = Vec::new();
    for (pose, iso) in poses {
        let map = iso.to_affine();
        let body = body.moved_by(&iso, t()).unwrap();
        let [x, y, z] = PINCH_AT;
        let corner = map.transform_point(Point3::new(x, y, z));
        for up in [1.0, -1.0] {
            let what = format!("{}, {pose}, the normal {up:+}x", joined.label);
            let plane = split_plane(corner, map.transform_vec(Vec3::new(up, 0.0, 0.0)), t());
            let r = match split(&body, &plane, t()) {
                Ok(r) => r,
                Err(e) => {
                    wrong.push(format!("{what}: refused {e:?}"));
                    continue;
                }
            };
            let parts = if up > 0.0 {
                [&r.above, &r.below]
            } else {
                [&r.below, &r.above]
            };
            for ((part, want), side) in parts.into_iter().zip(volumes).zip(["≥", "≤"]) {
                let what = format!("{what}, x {side} 1");
                let SplitPart::Body(b) = part else {
                    wrong.push(format!("{what}: empty"));
                    continue;
                };
                let v = topo::test_support::pinned_volume("the side", b, t()).volume;
                if (v - want).abs() >= 1e-9 * want + t().eps() {
                    wrong.push(format!("{what}: volume {v}, closed form {want}"));
                }
                let at_corner = b
                    .vertex_points()
                    .filter(|(_, p)| (*p - corner).norm() < 1e-9)
                    .count();
                if at_corner != 1 {
                    wrong.push(format!("{what}: {at_corner} vertices at the corner"));
                }
                let tiers = [
                    ("3", validate_geometric(b, t())),
                    ("3′", validate_pseudomanifold(b, b.records(), t())),
                ];
                for (tier, found) in tiers {
                    if found.is_err() {
                        wrong.push(format!("{what}: tier {tier}: {found:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **A hole of the section that touches its outline at the pinch is made one
/// loop with it.** A bar joins the prism to the cube round the pinch, and
/// closes one of the two gaps between them, so the section of `x ≥ 1` is one
/// region, with a triangular hole whose one corner is the pinch, on the
/// region's outline too.
///
/// Red where the contact leaves the hole unplaced (the split refuses
/// `UnplacedHole`), and where the two loops are not joined (`RingMeetsOuter`).
#[test]
fn a_hole_that_touches_the_outline_at_the_pinch_splits() {
    for (label, bars, voids) in [
        ("a bar beside", &[BESIDE][..], &[][..]),
        ("a bar over", &[OVER], &[]),
        (
            "a bar beside and a void in each",
            &[BESIDE],
            &[IN_PRISM, IN_CUBE],
        ),
    ] {
        splits_whole(&Joined { label, bars, voids });
    }
}

/// **Two holes of the section that touch each other at the pinch are made one
/// loop.** A bar closes each of the two gaps.
///
/// Red where the two holes are not decided apart (`UnplacedHole` beside the
/// other), and where they are not joined (`RingMeetsRing`).
#[test]
fn two_holes_that_touch_each_other_at_the_pinch_split() {
    splits_whole(&Joined {
        label: "both bars",
        bars: &[BESIDE, OVER],
        voids: &[],
    });
}

/// **A hole's rim that passes the pinch twice parts into the hole and the
/// island in it.** A frame round the cube is linked to the prism, so both gaps
/// are one hole of the section of `x ≥ 1`, and the cube's part of it is an
/// island that the pinch alone joined to the rest. The void in the cube is the
/// island's own hole.
///
/// Red where the rim is not parted (`UnplacedHole`), where the hole is made
/// the face and the island kept as the rim, and where the island's hole stays
/// with the frame.
#[test]
fn a_hole_whose_rim_passes_the_pinch_twice_leaves_an_island() {
    for (label, voids) in [
        ("a frame round the cube", &[][..]),
        (
            "a frame round the cube, a void in each",
            &[IN_PRISM, IN_CUBE],
        ),
    ] {
        splits_whole(&Joined {
            label,
            bars: &FRAME,
            voids,
        });
    }
}

/// **The section query places the holes that the split does**: one region,
/// with each hole that touches its outline or another at the pinch, and the
/// area of a thin slab about x = 1 over its thickness.
///
/// Red where the query refuses such a hole (`UnplacedHole`).
#[test]
fn the_section_through_the_pinch_places_the_holes_that_touch_there() {
    let plane = split_plane(Point3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), t());
    for (label, bars, holes) in [
        ("a bar beside", &[BESIDE][..], 1),
        ("both bars", &[BESIDE, OVER], 2),
    ] {
        let voids = &[];
        let joined = Joined { label, bars, voids };
        let section = topo::plane_section(&joined.body(), &plane, t())
            .unwrap_or_else(|e| panic!("{label}: {e:?}"));
        let [region] = &section.regions[..] else {
            panic!("{label}: {} regions", section.regions.len());
        };
        assert_eq!(region.holes.len(), holes, "{label}: its holes");
        let h = 1e-3;
        let slab = [([-1.0, 0.0, 0.0], h - 1.0), ([1.0, 0.0, 0.0], 1.0 + h)];
        let (area, want) = (region.area(), joined.volume_within(&slab) / (2.0 * h));
        assert!((area - want).abs() < 1e-4, "{label}: {area}, not {want}");
    }
}

// PROBE-BEGIN
#[test]
#[ignore = "probe"]
fn probe_sweep() {
    let seed: u64 = std::env::var("PSEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut rnd = move |lo: f64, hi: f64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        lo + (hi - lo) * ((state >> 11) as f64 / (1u64 << 53) as f64)
    };
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let n: usize = std::env::var("PN")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(40);
    for k in 0..n {
        let beside: Ranges = [
            (rnd(0.3, 0.9), rnd(1.1, 1.9)),
            (rnd(0.5, 0.95), rnd(1.6, 2.2)),
            (rnd(0.05, 0.3), rnd(0.35, 0.6)),
        ];
        let over: Ranges = [
            (rnd(0.3, 0.9), rnd(1.1, 1.9)),
            (rnd(0.05, 0.3), rnd(0.35, 0.6)),
            (rnd(0.5, 0.95), rnd(2.3, 2.9)),
        ];
        let mut bars: Vec<Ranges> = match k % 5 {
            0 => vec![beside],
            1 => vec![over],
            2 => vec![beside, over],
            3 => FRAME.to_vec(),
            _ => {
                let mut f = FRAME.to_vec();
                f.push(beside);
                f
            }
        };
        if k % 2 == 1 {
            bars.reverse();
        }
        let voids: &'static [Ranges] = if k % 3 == 0 {
            &[IN_PRISM, IN_CUBE]
        } else {
            &[]
        };
        let bars: &'static [Ranges] = Vec::leak(bars);
        let joined = Joined {
            label: "probe",
            bars,
            voids,
        };
        let Ok(body) = std::panic::catch_unwind(|| joined.body()) else {
            *tally.entry("no operand".into()).or_default() += 1;
            continue;
        };
        for m in 0..6 {
            let nrm = if m == 0 {
                [1.0, 0.0, 0.0]
            } else if m == 1 {
                [-1.0, 0.0, 0.0]
            } else if m == 2 {
                [0.0, 1.0, 0.0]
            } else {
                unit([rnd(-1.0, 1.0), rnd(-1.0, 1.0), rnd(-1.0, 1.0)])
            };
            let at = Point3::new(1.0, 1.0, 1.0);
            let plane = split_plane(at, Vec3::new(nrm[0], nrm[1], nrm[2]), t());
            let c = nrm[0] + nrm[1] + nrm[2];
            let kind = format!("{} m{}", k % 5, m.min(3));
            match split(&body, &plane, t()) {
                Err(e) => {
                    let d = format!("{e:?}");
                    let d: String = d.chars().take(70).collect();
                    println!("REFUSED {k} {nrm:?} {d}");
                    *tally.entry(format!("{kind} refused {d}")).or_default() += 1;
                }
                Ok(r) => {
                    for (part, cut) in [(&r.above, (nrm.map(|x| -x), -c)), (&r.below, (nrm, c))] {
                        let SplitPart::Body(b) = part else {
                            println!("WRONG empty {k}");
                            continue;
                        };
                        let want = joined.volume_within(&[cut]);
                        let v = topo::test_support::pinned_volume("s", b, t()).volume;
                        let ok = (v - want).abs() < 1e-8 * want + 100.0 * t().eps()
                            && validate_geometric(b, t()).is_ok()
                            && validate_pseudomanifold(b, b.records(), t()).is_ok();
                        if !ok {
                            println!("WRONG {k} {bars:?} {nrm:?} {v} {want}");
                        }
                        *tally
                            .entry(format!("{kind} {}", if ok { "ok" } else { "WRONG" }))
                            .or_default() += 1;
                    }
                }
            }
        }
    }
    println!("{tally:#?}");
}
// PROBE-END

/// **No tilt in the band reaches the fusion's escalation**
/// (`SplitFinishError::ConeCornerEscalated`'s doc). The cube's normal
/// `(1, δ, 0.7)` puts its trace on x = 1 within an angle of about δ of
/// the prism top's at the corner, the trace of the other cone; at δ a
/// few ε the fusion's wedge would read the two in band. Each such union
/// refuses before the split's fusion reads anything, in the union or in
/// the reduction, or splits. Red where the escalation is reached: the
/// variant then has a witness, and its doc and this row change.
#[test]
fn no_tilt_in_the_band_reaches_the_cone_corner_escalation() {
    let mut split_in_band = 0;
    for c in [0.5, 1.0, 2.0, 5.0, 10.0, 30.0] {
        let delta = c * t().eps();
        let Ok(topo::BooleanResult::Body(u)) =
            topo::union(&ell(), &cube_on(frame_along([1.0, delta, 0.7])), t())
        else {
            continue;
        };
        split_in_band += 1;
        for s in [1.0, -1.0] {
            let plane = split_plane(Point3::new(1.0, 1.0, 1.0), Vec3::new(s, 0.0, 0.0), t());
            let r = split(&u.body, &plane, t());
            assert!(
                !matches!(
                    r,
                    Err(topo::SplitError::Finish(
                        topo::SplitFinishError::ConeCornerEscalated { .. }
                    ))
                ),
                "δ = {c} ε, normal {s} x: the fusion's escalation is reached: {:?}",
                r.err()
            );
        }
    }
    assert!(
        split_in_band > 0,
        "no union in the band built, so no split reached the fusion"
    );
}

/// **The L's top plane records the cube's cone vertex on the section
/// face of the side under it.** The two-cone union split by `z = 1`, the
/// L's top plane, either way up. The cube's vertex at the pinch is
/// decided ON with one run, so it mints no null edge, and the side
/// `z ≤ 1`, whose section face runs on round the pinch (the L's top and
/// the cube's trace merged), holds it inside that face: one vertex–face
/// record citing its `SplitOn` row, the split's one row. The side
/// `z ≥ 1` records nothing. Both pass tier 3′ against their records, and
/// with the `z ≤ 1` side's records withheld its tier 3′ finds the vertex
/// as `UnrecordedContact { VertexOnFace }`.
///
/// Red where the split leaves the touch unrecorded: the `z ≤ 1` side's
/// tier 3′ on its records finds `UnrecordedContact { VertexOnFace }` at
/// the pinch.
#[test]
fn the_l_tops_plane_records_the_cubes_vertex_on_the_section_under_it() {
    let two = united(&ell(), &cube());
    for up in [true, false] {
        let what = format!("the normal {}", if up { "+z" } else { "−z" });
        let s = if up { 1.0 } else { -1.0 };
        let plane = split_plane(Point3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, s), t());
        let r = split(&two.body, &plane, t()).unwrap_or_else(|e| panic!("{what}: refused {e:?}"));
        let (under, over) = if up {
            (&r.below, &r.above)
        } else {
            (&r.above, &r.below)
        };
        let (SplitPart::Body(under), SplitPart::Body(over)) = (under, over) else {
            panic!("{what}: a side is empty");
        };
        for (side, b) in [("z ≤ 1", under), ("z ≥ 1", over)] {
            assert_eq!(
                validate_pseudomanifold(b, b.records(), t()),
                Ok(()),
                "{what}: {side}'s tier 3′ on its records"
            );
        }
        let bare = validate_pseudomanifold(under, &topo::ContactRecords::default(), t());
        assert!(
            bare.as_ref().is_err_and(|f| f.iter().any(|f| matches!(
                f,
                topo::ValidationError::UnrecordedContact {
                    contact: topo::CensusContact::VertexOnFace { .. },
                    ..
                }
            ))),
            "{what}: z ≤ 1's tier 3′ with its records withheld finds no unrecorded vertex on a \
             face: {bare:?}"
        );
        let [row] = r.coincidences.as_slice() else {
            panic!(
                "{what}: the split's rows {:?}, not the vertex's one",
                r.coincidences
            );
        };
        assert_eq!(row.site, topo::DecisionSite::SplitOn, "{what}: {row:?}");
        let [record] = under.records().rows() else {
            panic!(
                "{what}: z ≤ 1 records {:?}, not the vertex's one",
                under.records()
            );
        };
        let topo::ContactKind::VertexFace(v, _) = record.kind() else {
            panic!("{what}: z ≤ 1 records {record:?}, not a vertex on a face");
        };
        assert!(
            under
                .vertex_points()
                .any(|(k, p)| k == v && [p.x, p.y, p.z] == PINCH_AT),
            "{what}: the recorded vertex {v:?} is not at the pinch"
        );
        assert_eq!(under.records().decided(), vec![0], "{what}: its citation");
        assert!(
            over.records().is_empty(),
            "{what}: z ≥ 1 records {:?}",
            over.records()
        );
    }
}

/// **A one-run vertex on a section face's vertex needs no record.** The
/// two-cone union split through the pinch by the plane whose normal is
/// `(sin φ cos θ, sin φ sin θ, cos φ)` at `θ = 0.13`, `φ = 2π/3`: the
/// cube's vertex there is decided ON with one run, and the side holding
/// it places it on a vertex of a section face it does not bound, a copy
/// on its own point key (the review of PR 8743 found 46 of 93 tilts
/// through the pinch do this). The split builds, records nothing and
/// returns no row, and both sides pass tier 3′ on their empty records:
/// structural sharing needs no record. Red where a placement on a shared
/// point key is recorded, or refused.
#[test]
fn a_tilt_placing_the_pinch_on_a_section_vertex_builds_clean() {
    let two = united(&ell(), &cube());
    let (theta, phi) = (0.13f64, 2.0 * core::f64::consts::PI / 3.0);
    let n = Vec3::new(phi.sin() * theta.cos(), phi.sin() * theta.sin(), phi.cos());
    let plane = split_plane(Point3::new(1.0, 1.0, 1.0), n, t());
    let r = split(&two.body, &plane, t()).unwrap_or_else(|e| panic!("refused {e:?}"));
    assert!(
        r.coincidences.is_empty(),
        "the split's rows {:?}",
        r.coincidences
    );
    for (side, part) in [("above", &r.above), ("below", &r.below)] {
        let SplitPart::Body(b) = part else {
            panic!("{side}: empty");
        };
        assert!(b.records().is_empty(), "{side} records {:?}", b.records());
        assert_eq!(
            validate_pseudomanifold(b, b.records(), t()),
            Ok(()),
            "{side}'s tier 3′"
        );
    }
}
