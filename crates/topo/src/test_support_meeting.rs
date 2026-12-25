//! **Holes meeting at one vertex of a plate's top**, and the check the
//! rows over them read: the fixture geometry the topo and editor-core
//! suites build the same bodies from, each through its own door (an
//! Euler-op prism here, a sketch and an extrude there).
//!
//! The plate is `[0, 3] × [0, 2] × [0, 1]`; each hole is a right prism
//! along an axis tilted out of its footprint, towards a bearing of its
//! own ([`Hole::lean`]). Leant along their bisectors ([`wedge`]) the
//! prisms move apart above the top and meet only at [`MEET`]; leant
//! across one another ([`leaned`], [`arch`]) they may cross above it.
//! The poses ([`Pose`], [`poses`]) move the whole scene rigidly.

use crate::AtRestBody;
use crate::body::Body;
use crate::entity::{FaceKey, HalfEdgeKey, LoopBoundary};
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::test_support::finished;
use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, line, plane, prism_ops,
};
use geom_core::{Point3, Tol};

/// The plate, `[x, y, z]` bounds.
pub const PLATE: [(f64, f64); 3] = [(0.0, 3.0), (0.0, 2.0), (0.0, 1.0)];

/// Where the holes meet: a vertex of the plate's top.
pub const MEET: [f64; 3] = [1.5, 1.0, 1.0];

/// A hole in the plate's top: its footprint (counterclockwise from +z,
/// one corner at [`MEET`]), the bearing its axis leans towards, and the
/// prism's reach below [`MEET`] and its length, along the axis.
pub struct Hole {
    pub footprint: Vec<(f64, f64)>,
    pub lean: f64,
    pub below: f64,
    pub length: f64,
}

/// The axis's tilt: horizontal travel per unit rise.
const TILT: f64 = 0.3;

impl Hole {
    /// The tilted frame the prism stands on, `[origin, u, v, n]`: origin
    /// `below` under [`MEET`] along the axis `n`, `u` horizontal,
    /// `u × v = n`.
    pub fn frame(&self) -> [[f64; 3]; 4] {
        let (s, c) = geom_core::Real::sin_cos(self.lean.to_radians());
        let k = TILT.mul_add(TILT, 1.0).sqrt();
        let n = [TILT * c / k, TILT * s / k, 1.0 / k];
        let u = [-s, c, 0.0];
        let v = [
            n[1] * u[2] - n[2] * u[1],
            n[2] * u[0] - n[0] * u[2],
            n[0] * u[1] - n[1] * u[0],
        ];
        let o = [0, 1, 2].map(|i| MEET[i] - self.below * n[i]);
        [o, u, v, n]
    }

    /// The footprint projected along the axis into the frame.
    pub fn profile(&self) -> Vec<(f64, f64)> {
        let [o, u, v, _] = self.frame();
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        self.footprint
            .iter()
            .map(|&(x, y)| {
                let d = [x - o[0], y - o[1], 1.0 - o[2]];
                (dot(d, u), dot(d, v))
            })
            .collect()
    }

    /// The prism's volume above the plate's top: the profile's area
    /// times the axial length above the top at its centroid, the height
    /// above the top being affine over the profile.
    pub fn above(&self) -> f64 {
        let [o, u, v, n] = self.frame();
        let p = self.profile();
        let (mut a, mut cx, mut cy) = (0.0, 0.0, 0.0);
        for i in 0..p.len() {
            let ((x0, y0), (x1, y1)) = (p[i], p[(i + 1) % p.len()]);
            let w = x0 * y1 - x1 * y0;
            a += w / 2.0;
            cx += (x0 + x1) * w / 6.0;
            cy += (y0 + y1) * w / 6.0;
        }
        let z = o[2] + (cx / a) * u[2] + (cy / a) * v[2];
        a * (self.length - (1.0 - z) / n[2])
    }
}

/// A wedge over the sector `a0..a1` (degrees) of radius 0.4 about
/// [`MEET`], leaning along its bisector; `k` staggers its reach and
/// length.
pub fn wedge(a0: f64, a1: f64, k: usize) -> Hole {
    notch(a0, a1, k, 0.4)
}

/// [`wedge`] leaning towards the bearing `lean` (degrees) rather than
/// along its bisector: leant across another hole's sector, the prisms'
/// runs at [`MEET`] can nest about the top's normal.
pub fn leaned(a0: f64, a1: f64, k: usize, lean: f64) -> Hole {
    Hole {
        lean,
        ..wedge(a0, a1, k)
    }
}

/// [`wedge`] of radius `r`: past the plate's edge where `r` reaches it,
/// so its hole notches the top's boundary rather than lying inside it.
pub fn notch(a0: f64, a1: f64, k: usize, r: f64) -> Hole {
    let at = |a: f64| {
        let (s, c) = geom_core::Real::sin_cos(a.to_radians());
        (r.mul_add(c, MEET[0]), r.mul_add(s, MEET[1]))
    };
    let k = k as f64;
    Hole {
        footprint: vec![(MEET[0], MEET[1]), at(a0), at(a1)],
        lean: (a0 + a1) / 2.0,
        below: 0.03f64.mul_add(-k, 0.5),
        length: 0.11f64.mul_add(-k, 1.5),
    }
}

/// An L-shaped hole whose reflex corner is [`MEET`], leaving the
/// quadrant x < 1.5, y < 1 free and leaning away from it.
pub fn ell() -> Hole {
    Hole {
        footprint: vec![
            (1.0, 1.0),
            (1.5, 1.0),
            (1.5, 0.5),
            (2.0, 0.5),
            (2.0, 1.5),
            (1.0, 1.5),
        ],
        lean: 45.0,
        below: 0.43,
        length: 1.37,
    }
}

pub fn two_wedges() -> Vec<Hole> {
    vec![wedge(0.0, 50.0, 0), wedge(120.0, 170.0, 1)]
}

pub fn three_wedges() -> Vec<Hole> {
    vec![
        wedge(0.0, 50.0, 0),
        wedge(120.0, 170.0, 1),
        wedge(240.0, 290.0, 2),
    ]
}

pub fn four_wedges() -> Vec<Hole> {
    vec![
        wedge(0.0, 50.0, 0),
        wedge(90.0, 140.0, 1),
        wedge(180.0, 230.0, 2),
        wedge(270.0, 320.0, 3),
    ]
}

/// Three wedges on one side, leaving the top a reflex sector at [`MEET`].
pub fn wedges_on_one_side() -> Vec<Hole> {
    vec![
        wedge(0.0, 40.0, 0),
        wedge(60.0, 100.0, 1),
        wedge(120.0, 160.0, 2),
    ]
}

/// An L-shaped hole and two wedges in the quadrant it leaves.
pub fn ell_and_wedges() -> Vec<Hole> {
    vec![ell(), wedge(190.0, 220.0, 1), wedge(235.0, 260.0, 2)]
}

/// Three wedges leant across one another ([`leaned`]): the first two
/// turned 60° and 240° off their bisectors. Their prisms' union meets
/// the top at [`MEET`] with three Out runs, one with the others on
/// either side of it about the top's normal.
pub fn arch() -> Vec<Hole> {
    vec![
        leaned(0.0, 30.0, 0, 75.0),
        leaned(120.0, 150.0, 1, 375.0),
        wedge(240.0, 270.0, 2),
    ]
}

/// A pyramid's base corners in the plane half a unit along +x from
/// [`MEET`], from `(y, z)` on a grid of unit steps, `y` from 0 to its
/// largest: `y` centred and scaled to span 0.75, `z` scaled by 0.2.
/// Each crossing of `z = 0` is a germ of [`apex_pyramid`]'s apex on the
/// plate's top, in order along `y`.
fn meander(path: &[(f64, f64)]) -> Vec<[f64; 3]> {
    let top = path.iter().map(|&(y, _)| y).fold(0.0, f64::max);
    path.iter()
        .map(|&(y, z)| [0.5, (y - top / 2.0) * (0.75 / top), z * 0.2])
        .collect()
}

/// [`apex_pyramid`]'s base for one run above the top: a triangle with
/// one corner above it.
#[must_use]
pub fn single_arch() -> Vec<[f64; 3]> {
    meander(&[(0.0, -1.0), (2.0, -1.0), (1.0, 1.0)])
}

/// [`apex_pyramid`]'s base for two runs above the top, apart: a zigzag
/// of two arches up, each run's germs neighbours along the top.
#[must_use]
pub fn zigzag() -> Vec<[f64; 3]> {
    meander(&[
        (0.0, -1.0),
        (4.0, -1.0),
        (3.0, 1.0),
        (2.0, -0.5),
        (1.0, 1.0),
    ])
}

/// [`apex_pyramid`]'s base for three runs above the top, apart: a crown
/// of three arches up.
#[must_use]
pub fn crown() -> Vec<[f64; 3]> {
    meander(&[
        (0.0, -1.0),
        (6.0, -1.0),
        (5.0, 1.0),
        (4.0, -0.5),
        (3.0, 1.0),
        (2.0, -0.5),
        (1.0, 1.0),
    ])
}

/// The volume of [`apex_pyramid`] over `base`, and of its part below the
/// top, in closed form: the base lies in the plane half a unit from the
/// apex, so each is a sixth of the area its polygon bounds there, the
/// part below the top over the polygon clipped to `z < 0`.
#[must_use]
pub fn pyramid_volumes(base: &[[f64; 3]]) -> (f64, f64) {
    let area = |poly: &[(f64, f64)]| {
        (0..poly.len())
            .map(|i| {
                let ((y0, z0), (y1, z1)) = (poly[i], poly[(i + 1) % poly.len()]);
                y0 * z1 - y1 * z0
            })
            .sum::<f64>()
            .abs()
            / 2.0
    };
    let poly: Vec<(f64, f64)> = base.iter().map(|q| (q[1], q[2])).collect();
    let mut below = Vec::new();
    for i in 0..poly.len() {
        let ((y0, z0), (y1, z1)) = (poly[i], poly[(i + 1) % poly.len()]);
        if z0 < 0.0 {
            below.push((y0, z0));
        }
        if (z0 < 0.0) != (z1 < 0.0) {
            below.push((y0 + (y1 - y0) * z0 / (z0 - z1), 0.0));
        }
    }
    (area(&poly) / 6.0, area(&below) / 6.0)
}

/// [`apex_pyramid`]'s base for three runs nested under one: above the
/// top one wide arch over two narrow ones, which cut notches into it,
/// and three legs below. Each run's two germs are neighbours along the
/// top, the wide arch's across the ends. The pyramid holds 0.055, 0.015
/// of it below the top.
#[must_use]
pub fn comb() -> Vec<[f64; 3]> {
    meander(&[
        (0.0, 2.0),
        (5.0, 2.0),
        (5.0, -1.0),
        (4.0, -1.0),
        (4.0, 1.0),
        (3.0, 1.0),
        (3.0, -1.0),
        (2.0, -1.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, -1.0),
        (0.0, -1.0),
    ])
}

/// [`apex_pyramid`]'s base for three runs one inside another above the
/// top, the arch cone: the middle run has the outer on one side and the
/// inner on the other, so its two germs are not neighbours along the
/// top, and the ring's struts form a path.
#[must_use]
pub fn arch_cone() -> Vec<[f64; 3]> {
    meander(&[
        (0.0, 3.0),
        (5.0, 3.0),
        (5.0, -2.0),
        (2.0, -2.0),
        (2.0, 1.0),
        (3.0, 1.0),
        (3.0, -1.0),
        (4.0, -1.0),
        (4.0, 2.0),
        (1.0, 2.0),
        (1.0, -1.0),
        (0.0, -1.0),
    ])
}

/// [`apex_pyramid`]'s base for five runs above the top: one over two,
/// each over one more. The ring's struts form a tree with a node of
/// three struts and two of two, deeper than a path.
#[must_use]
pub fn branching_cone() -> Vec<[f64; 3]> {
    meander(&[
        (0.0, 3.0),
        (9.0, 3.0),
        (9.0, -2.0),
        (6.0, -2.0),
        (6.0, 1.0),
        (7.0, 1.0),
        (7.0, -1.0),
        (8.0, -1.0),
        (8.0, 2.0),
        (5.0, 2.0),
        (5.0, -2.0),
        (2.0, -2.0),
        (2.0, 1.0),
        (3.0, 1.0),
        (3.0, -1.0),
        (4.0, -1.0),
        (4.0, 2.0),
        (1.0, 2.0),
        (1.0, -1.0),
        (0.0, -1.0),
    ])
}

/// The holes inside the top, labelled: [`two_wedges`] and the four
/// fixtures after it.
pub fn inner_rows() -> Vec<(&'static str, Vec<Hole>)> {
    vec![
        ("two wedges", two_wedges()),
        ("three wedges", three_wedges()),
        ("four wedges", four_wedges()),
        ("three wedges on one side", wedges_on_one_side()),
        ("an L and two wedges", ell_and_wedges()),
    ]
}

/// Holes of which some notch the top's boundary ([`notch`]), labelled:
/// the top less them is several faces of one plane meeting at
/// [`MEET`].
pub fn notch_rows() -> Vec<(&'static str, Vec<Hole>)> {
    vec![
        (
            "three notches",
            vec![
                notch(80.0, 100.0, 0, 2.0),
                notch(200.0, 220.0, 1, 2.5),
                notch(320.0, 340.0, 2, 2.5),
            ],
        ),
        (
            "two notches and a wedge",
            vec![
                notch(80.0, 100.0, 0, 2.0),
                notch(260.0, 280.0, 1, 2.0),
                wedge(150.0, 200.0, 2),
            ],
        ),
        (
            "two notches and two wedges",
            vec![
                notch(80.0, 100.0, 0, 2.0),
                notch(260.0, 280.0, 1, 2.0),
                wedge(150.0, 200.0, 2),
                wedge(330.0, 20.0 + 360.0, 3),
            ],
        ),
        (
            "a notch and two wedges apart",
            vec![
                notch(80.0, 100.0, 0, 2.0),
                wedge(200.0, 230.0, 1),
                wedge(250.0, 280.0, 2),
            ],
        ),
        (
            "a wide notch and two wedges",
            vec![
                notch(30.0, 150.0, 0, 2.0),
                wedge(200.0, 230.0, 1),
                wedge(300.0, 330.0, 2),
            ],
        ),
        (
            "a notch and two wedges",
            vec![
                notch(80.0, 100.0, 0, 2.0),
                wedge(150.0, 200.0, 1),
                wedge(300.0, 350.0, 2),
            ],
        ),
    ]
}

/// **Every face's corners at one vertex are angularly disjoint** about
/// the face's Newell normal: a loop through a vertex twice or more,
/// or two loops through one vertex, pass their corners there without
/// crossing. A corner sweeps counterclockwise from its leaving edge to
/// its arriving one, the face on the left. Corners are grouped by
/// point, two corners lying on one point where they are no further
/// apart than `tol`'s escalation distance `K·ε`, so the corners of
/// several vertices on one point (a pinch split per cone) are compared
/// too, and distinct vertices any further apart are not.
///
/// A corner whose two edges leave along one direction is read by
/// [`corner_sweep`]: a slit's tip, a full turn, or a spur's, refused.
///
/// It reads planar faces with straight edges of positive length and an
/// outer loop that is a cycle, and refuses any other face rather than
/// measure it.
pub fn corners_disjoint(body: &Body<f64>, tol: Tol) -> Result<(), String> {
    use std::f64::consts::TAU;
    for (fk, f) in body.faces() {
        if !matches!(body.get_surface(f.surface), Ok(geom::Surface::Plane { .. })) {
            return Err(format!(
                "{fk:?} is not planar: the check reads planar faces"
            ));
        }
        if !matches!(
            body.get_loop(f.outer).map(|l| &l.boundary),
            Some(LoopBoundary::Cycle { .. })
        ) {
            return Err(format!("{fk:?}: its outer loop is not a cycle"));
        }
        let cycles = cycles_of(body, fk);
        assert!(
            !cycles.is_empty(),
            "{fk:?}: a face with an outer cycle has no cycles"
        );
        for &he in cycles.iter().flatten() {
            let straight = body
                .get_half_edge(he)
                .and_then(|h| body.get_edge(h.edge))
                .and_then(|e| body.get_curve_geom(e.curve))
                .and_then(|c| c.certified())
                .is_some_and(|c| !c.carrier().is_curved());
            if !straight {
                return Err(format!(
                    "{fk:?}: {he:?} is not a straight edge: the check reads straight edges"
                ));
            }
        }
        let pt = |he| {
            body.half_edge_start_point(he)
                .ok_or_else(|| format!("{he:?} has no start point"))
        };
        let outer = cycles[0]
            .iter()
            .map(|&he| pt(he))
            .collect::<Result<Vec<_>, _>>()?;
        let (mut nx, mut ny, mut nz) = (0.0, 0.0, 0.0);
        for i in 0..outer.len() {
            let (a, b) = (outer[i], outer[(i + 1) % outer.len()]);
            nx += (a.y - b.y) * (a.z + b.z);
            ny += (a.z - b.z) * (a.x + b.x);
            nz += (a.x - b.x) * (a.y + b.y);
        }
        let n = geom_core::Vec3::new(nx, ny, nz).normalize();
        let seed = if n.x.abs() < 0.9 {
            geom_core::Vec3::new(1.0, 0.0, 0.0)
        } else {
            geom_core::Vec3::new(0.0, 1.0, 0.0)
        };
        let u = n.cross(seed).normalize();
        let v = n.cross(u);
        let mut corners: Vec<(Point3<f64>, f64, f64)> = Vec::new();
        for (c, cycle) in cycles.iter().enumerate() {
            let points = cycle
                .iter()
                .map(|&he| pt(he))
                .collect::<Result<Vec<_>, _>>()?;
            for i in 0..cycle.len() {
                let (from, sweep) = corner_sweep(&points, i, [u, v], c > 0)
                    .map_err(|what| format!("{fk:?}: {what} at {:?}", cycle[i]))?;
                corners.push((points[i], from, sweep));
            }
        }
        // One point: corners chained within `K·ε` of one another.
        let near = tol.eps() * tol.k();
        let mut group: Vec<usize> = (0..corners.len()).collect();
        let root = |g: &[usize], mut i: usize| {
            while g[i] != i {
                i = g[i];
            }
            i
        };
        for i in 0..corners.len() {
            for j in i + 1..corners.len() {
                if corners[i].0.distance(corners[j].0) <= near {
                    let (a, b) = (root(&group, i), root(&group, j));
                    group[a.max(b)] = a.min(b);
                }
            }
        }
        for i in 0..corners.len() {
            for j in i + 1..corners.len() {
                if root(&group, i) != root(&group, j) {
                    continue;
                }
                let ((p, a, sa), (_, b, sb)) = (corners[i], corners[j]);
                if (b - a).rem_euclid(TAU) < sa - 1e-9 || (a - b).rem_euclid(TAU) < sb - 1e-9 {
                    return Err(format!("{fk:?}: two corners at {:?} overlap", at(p)));
                }
            }
        }
    }
    Ok(())
}

/// The corner of a cycle `points` at its `i`th corner, in the plane
/// frame `[u, v]`: the angle its leaving edge points at, and how far it
/// sweeps counterclockwise to its arriving edge, the face on the left.
/// `ring` says the cycle is a ring of its face, which lies outside it.
///
/// A corner whose two edges leave along one direction is the tip of a
/// slit, a full turn, where the face lies round it (the rest of the
/// cycle winds round the tip, or for a ring does not), and of a spur out
/// of the face where it does not, which is refused.
fn corner_sweep(
    points: &[Point3<f64>],
    i: usize,
    [u, v]: [geom_core::Vec3<f64>; 2],
    ring: bool,
) -> Result<(f64, f64), &'static str> {
    use std::f64::consts::TAU;
    let m = points.len();
    let angle =
        |d: geom_core::Vec3<f64>| geom_core::Real::atan2(d.dot(v), d.dot(u)).rem_euclid(TAU);
    let (prev, here, next) = (points[(i + m - 1) % m], points[i], points[(i + 1) % m]);
    let (out, back) = (next - here, prev - here);
    if out.norm() < 1e-12 || back.norm() < 1e-12 {
        return Err("a zero-length edge");
    }
    let from = angle(out);
    let sweep = (angle(back) - from).rem_euclid(TAU);
    if (1e-9..=TAU - 1e-9).contains(&sweep) {
        return Ok((from, sweep));
    }
    let rest: Vec<_> = (1..m).map(|k| points[(i + k) % m] - here).collect();
    let crossings = (0..rest.len())
        .filter(|&k| {
            let (a, b) = (rest[k], rest[(k + 1) % rest.len()]);
            let (au, av, bu, bv) = (a.dot(u), a.dot(v), b.dot(u), b.dot(v));
            (av > 0.0) != (bv > 0.0) && au + (bu - au) * (0.0 - av) / (bv - av) > 0.0
        })
        .count();
    if (crossings % 2 == 1) == ring {
        return Err(
            "a corner whose edges leave along one direction, the tip of a spur out of the face",
        );
    }
    Ok((from, TAU))
}

/// The half-edge cycles of a face's loops, outer first
/// ([`crate::live::FaceView::cycles`]); a lone-vertex loop has none.
pub fn cycles_of(body: &Body<f64>, fk: FaceKey) -> Vec<Vec<HalfEdgeKey>> {
    body.proven_face(fk)
        .cycles()
        .map(|(_, cycle)| cycle)
        .collect()
}

/// A point rounded to a micron.
pub type Point = (i64, i64, i64);

/// `p` rounded to a micron.
pub fn at(p: Point3<f64>) -> Point {
    let n = |x: f64| (x * 1e6).round() as i64;
    (n(p.x), n(p.y), n(p.z))
}

/// A body's geometry, key-free: each face by the points of its loops'
/// vertices, each edge by its ends' points, as sorted multisets.
///
/// # Panics
///
/// Where a half-edge of `body` has no start point: a body that is not
/// live.
#[must_use]
#[allow(clippy::expect_used)]
pub fn shape(body: &Body<f64>) -> (Vec<Vec<Point>>, Vec<[Point; 2]>) {
    let pt = |he| {
        at(body
            .half_edge_start_point(he)
            .expect("a half-edge of a live body has a start point"))
    };
    let mut faces: Vec<Vec<Point>> = body
        .faces()
        .map(|(fk, _)| {
            let mut ps: Vec<Point> = cycles_of(body, fk).into_iter().flatten().map(pt).collect();
            ps.sort_unstable();
            ps
        })
        .collect();
    faces.sort_unstable();
    let mut edges: Vec<[Point; 2]> = body
        .edges()
        .map(|(_, e)| {
            let mut ps = [e.he_plus, e.he_minus].map(pt);
            ps.sort_unstable();
            ps
        })
        .collect();
    edges.sort_unstable();
    (faces, edges)
}

/// Every order of `0..n`.
pub fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for order in orders(n - 1) {
        for i in 0..n {
            let mut o = order.clone();
            o.insert(i, n - 1);
            out.push(o);
        }
    }
    out
}

/// A rigid motion of the whole scene: `x ↦ r x + t`.
pub struct Pose {
    /// Its name in a row's labels.
    pub label: &'static str,
    r: [[f64; 3]; 3],
    t: [f64; 3],
}

impl Pose {
    /// The turn by `angle` about `axis`, then the shift `t`.
    pub fn turn(label: &'static str, axis: [f64; 3], angle: f64, t: [f64; 3]) -> Self {
        let l = axis.iter().map(|a| a.powi(2)).sum::<f64>().sqrt();
        let [x, y, z] = axis.map(|a| a / l);
        let (s, c) = geom_core::Real::sin_cos(angle);
        let d = 1.0 - c;
        let r = [
            [c + x.powi(2) * d, x * y * d - z * s, x * z * d + y * s],
            [y * x * d + z * s, c + y.powi(2) * d, y * z * d - x * s],
            [z * x * d - y * s, z * y * d + x * s, c + z.powi(2) * d],
        ];
        Self { label, r, t }
    }

    /// The pose then `self`.
    pub fn after(self, first: &Self) -> Self {
        let r = [0, 1, 2]
            .map(|i| [0, 1, 2].map(|j| (0..3).map(|k| self.r[i][k] * first.r[k][j]).sum::<f64>()));
        let t =
            [0, 1, 2].map(|i| (0..3).map(|k| self.r[i][k] * first.t[k]).sum::<f64>() + self.t[i]);
        Self {
            label: self.label,
            r,
            t,
        }
    }

    /// `p` moved.
    pub fn at(&self, p: [f64; 3]) -> Point3<f64> {
        let q = [0, 1, 2].map(|i| (0..3).map(|k| self.r[i][k] * p[k]).sum::<f64>() + self.t[i]);
        Point3::new(q[0], q[1], q[2])
    }
}

impl Pose {
    /// The identity.
    pub fn rest() -> Self {
        Self::turn("at rest", [0.0, 0.0, 1.0], 0.0, [0.0, 0.0, 0.0])
    }
}

/// The scene's poses: at rest, turned about the top's normal, turned in
/// general, and flipped (the top facing −z) at rest and turned.
pub fn poses() -> Vec<Pose> {
    let flip = || {
        Pose::turn(
            "flipped",
            [1.0, 0.0, 0.0],
            std::f64::consts::PI,
            [0.0, 0.0, 0.0],
        )
    };
    vec![
        Pose::rest(),
        Pose::turn("turned about z", [0.0, 0.0, 1.0], 0.65, [0.0, 0.0, 0.0]),
        Pose::turn("turned", [1.0, 2.0, 3.0], 0.7, [0.3, -0.2, 0.5]),
        flip(),
        Pose::turn(
            "flipped and turned",
            [-2.0, 1.0, 1.0],
            1.1,
            [-0.4, 0.1, 0.3],
        )
        .after(&flip()),
    ]
}

/// A box `[x, y, z]` placed by `pose`, built under the caller's `tol`.
pub fn posed_box(what: &str, b: [(f64, f64); 3], pose: &Pose, tol: Tol) -> AtRestBody<f64> {
    posed_boxes(what, &[b], pose, tol)
}

/// The multiples of ε [`sunk_on_an_edge`] is swept at by a row that
/// needs the sweep to escalate on the sunk box's far edge: together they
/// span the dips at which it escalates there at some pose of each ε row.
pub const ESCALATING_DIPS: [f64; 3] = [10.0, 300.0, 1000.0];

/// **A box sunk on an edge into a cube**, at `pose`: the unit cube, and a
/// box `[0, 1] × [0.2, 0.8] × [0, 1]` stood on its top and turned about
/// the line `x = 0.25` on the top until its far bottom edge sinks `dip`
/// into the cube. It rests on the top along that line, and its walls
/// pierce the top. Each is its own solid.
///
/// # Panics
///
/// Where the two do not graft.
#[allow(clippy::unwrap_used)]
pub fn sunk_on_an_edge(pose: &Pose, dip: f64, tol: Tol) -> Body<f64> {
    let cube = posed_box("the cube", [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)], pose, tol);
    let tilt = Pose::turn(
        "tilt",
        [0.0, 1.0, 0.0],
        geom_core::Real::asin(dip / 0.75),
        [0.25, 0.0, 1.0],
    );
    let tilted = Pose::rest().after(pose).after(&tilt);
    let sunk = posed_box(
        "the sunk box",
        [(0.0, 1.0), (0.2, 0.8), (0.0, 1.0)],
        &tilted,
        tol,
    );
    let mut body = cube.into_body();
    crate::instance::graft_disjoint(&mut body, &sunk).unwrap();
    body
}

/// A hole's prism placed by `pose`, built under the caller's `tol`.
pub fn posed_prism(h: &Hole, pose: &Pose, tol: Tol) -> AtRestBody<f64> {
    let [o, u, v, n] = h.frame();
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        &h.profile(),
        (0.0, h.length),
        |x, y, z| pose.at([0, 1, 2].map(|i| o[i] + x * u[i] + y * v[i] + z * n[i])),
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    finished("a tilted prism", body, tol)
}

/// A pyramid placed by `pose`, built under the caller's `tol`: its apex,
/// and its base's corners counterclockwise seen from the apex's side.
///
/// # Panics
///
/// Where an Euler operator refuses, or the pyramid is not a finished
/// body (a base wound clockwise from the apex is inside out).
#[allow(clippy::panic)]
pub fn posed_pyramid(base: &[[f64; 3]], apex: [f64; 3], pose: &Pose, tol: Tol) -> AtRestBody<f64> {
    posed_pyramid_at::<f64>(base, apex, pose, tol)
}

/// [`posed_pyramid`] at any scalar the Euler operators take, its posed
/// corners lifted.
///
/// # Panics
///
/// As [`posed_pyramid`].
#[allow(clippy::panic)]
pub fn posed_pyramid_at<T: geom_core::Decide + crate::AtRestPolicy>(
    base: &[[f64; 3]],
    apex: [f64; 3],
    pose: &Pose,
    tol: Tol,
) -> T::Finished {
    posed_pyramid_kept::<T>(base, apex, pose, tol)
        .unwrap_or_else(|e| panic!("a pyramid is not a finished body: {e:?}"))
}

/// [`posed_pyramid`], with the at-rest gate's refusal kept rather than
/// panicked on.
///
/// # Errors
///
/// The at-rest gate's findings.
///
/// # Panics
///
/// Where an Euler operator refuses.
pub(crate) fn posed_pyramid_kept<T: geom_core::Decide + crate::AtRestPolicy>(
    base: &[[f64; 3]],
    apex: [f64; 3],
    pose: &Pose,
    tol: Tol,
) -> Result<T::Finished, crate::NotFinished> {
    let body = posed_pyramid_ungated(base, apex, pose, tol);
    T::finish(crate::Built::of(body), tol)
}

/// The body of [`posed_pyramid`] before the at-rest gate reads it.
///
/// # Panics
///
/// Where an Euler operator refuses.
#[allow(clippy::unwrap_used)]
pub(crate) fn posed_pyramid_ungated<T: geom_core::Decide + crate::AtRestPolicy>(
    base: &[[f64; 3]],
    apex: [f64; 3],
    pose: &Pose,
    tol: Tol,
) -> Body<T> {
    let n = base.len();
    assert!(n >= 3, "a pyramid needs at least three base corners");
    let lift = |q: [f64; 3]| pose.at(q).map(geom_core::test_support::fixture::<T>);
    let bot: Vec<_> = base.iter().map(|&q| lift(q)).collect();
    let top = lift(apex);
    let face = |corners: &[Point3<T>]| FaceSurface::New {
        surface: plane(corners, tol),
        sense: geom_brep::FaceSense::ALONG,
    };
    let mut body = Body::<T>::new();
    let seed = body.mvfs(bot[0], geom_brep::FaceSense::ALONG).unwrap();
    let mut chain = vec![
        body.mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            bot[1],
            line(bot[0], bot[1]),
            tol,
        )
        .unwrap(),
    ];
    for i in 2..n {
        let at = chain[i - 2].he_minus;
        let e = body.mev(
            MevSite::Fan { he1: at, he2: at },
            bot[i],
            line(bot[i - 1], bot[i]),
            tol,
        );
        chain.push(e.unwrap());
    }
    // The base, outward away from the apex: the corners reversed.
    let corners: Vec<_> = core::iter::once(seed.vertex)
        .chain(chain.iter().map(|m| m.vertex))
        .collect();
    let he_last = body
        .find_half_edge(seed.face, corners[n - 1], corners[n - 2])
        .unwrap();
    let rev: Vec<_> = core::iter::once(bot[0])
        .chain(bot[1..].iter().rev().copied())
        .collect();
    let bottom = body
        .mef(
            MefSite::Chords {
                he1: he_last,
                he2: chain[0].he_plus,
            },
            line(bot[n - 1], bot[0]),
            face(&rev),
            tol,
        )
        .unwrap();
    // The apex up from the first corner, then one side face per base
    // edge; the seed face is the last side.
    let at = chain[0].he_plus;
    let strut = body
        .mev(
            MevSite::Fan { he1: at, he2: at },
            top,
            line(bot[0], top),
            tol,
        )
        .unwrap();
    let mut he1 = strut.he_minus;
    for i in 1..n {
        let he2 = if i < n - 1 {
            chain[i].he_plus
        } else {
            bottom.he_plus
        };
        let side = body
            .mef(
                MefSite::Chords { he1, he2 },
                line(top, bot[i]),
                face(&[bot[i - 1], bot[i], top]),
                tol,
            )
            .unwrap();
        he1 = side.he_plus;
    }
    body.set_face_surface(seed.face, face(&[bot[n - 1], bot[0], top]))
        .unwrap();
    describe_as_intersections(&mut body, tol);
    body
}

/// Three base corners relative to [`MEET`]: two at radius `r` 15° either
/// side of `bearing` (degrees) and one at `0.6 r` on it, `rise` above
/// it (below, where `rise` is negative).
#[must_use]
pub fn corners(bearing: f64, rise: f64, r: f64) -> [[f64; 3]; 3] {
    let corner = |d: f64, r: f64| {
        let (s, c) = geom_core::Real::sin_cos((bearing + d).to_radians());
        [r * c, r * s, rise]
    };
    [corner(15.0, r), corner(-15.0, r), corner(0.0, 0.6 * r)]
}

/// Corners mixing `base`'s by the weights `w`, one row per corner,
/// scaled by `s`: inside `base`'s cone where every weight is positive.
#[must_use]
pub fn mix(base: [[f64; 3]; 3], w: [[f64; 3]; 3], s: f64) -> [[f64; 3]; 3] {
    w.map(|w| [0, 1, 2].map(|k| s * (0..3).map(|i| w[i] * base[i][k]).sum::<f64>()))
}

/// Corners whose cone lies inside `base`'s: each mixes `base`'s three
/// 3 : 1 : 1 ([`mix`]), scaled by `s`, so the pyramid on them reaches
/// past `base`'s where `s` exceeds 1.
#[must_use]
pub fn nest(base: [[f64; 3]; 3], s: f64) -> [[f64; 3]; 3] {
    let (a, b) = (0.6, 0.2);
    mix(base, [[a, b, b], [b, a, b], [b, b, a]], s)
}

/// Base corners relative to [`MEET`] of a pyramid lying on the top, its
/// link running along it: two above it, at 40° and 80°, and one `lift`
/// off it at 60°.
#[must_use]
pub fn lying(lift: f64) -> [[f64; 3]; 3] {
    [
        bearing(80.0, 0.4, 0.5),
        bearing(40.0, 0.4, 0.5),
        bearing(60.0, 0.5, lift),
    ]
}

/// Pyramids beside the lying one's ray along the top, at 60°: one
/// hanging below the top with an edge on the ray; one standing with an
/// edge on it, beside the lying one; one holding the lying one; one
/// inside it, an edge on the ray; and one hanging whose face continues
/// the lying one's across the ray. Each touches the top and pairs with
/// the lying one's apex there.
#[must_use]
pub fn along_lying_ray() -> [(&'static str, [[f64; 3]; 3]); 5] {
    let [up, _, ray] = lying(0.0);
    [
        (
            "under the lying pyramid's ray",
            [
                bearing(60.0, 0.3, 0.0),
                bearing(100.0, 0.4, -0.3),
                bearing(20.0, 0.4, -0.3),
            ],
        ),
        (
            "on the lying pyramid's ray, beside it",
            [
                bearing(60.0, 0.3, 0.0),
                bearing(110.0, 0.4, 0.2),
                bearing(150.0, 0.4, 0.4),
            ],
        ),
        (
            "around the lying pyramid",
            [
                bearing(60.0, 0.6, 0.0),
                bearing(30.0, 0.6, 0.7),
                bearing(90.0, 0.6, 0.7),
            ],
        ),
        (
            "inside the lying pyramid",
            [
                bearing(60.0, 0.3, 0.0),
                bearing(55.0, 0.3, 0.1),
                bearing(65.0, 0.3, 0.1),
            ],
        ),
        (
            "continuing the lying pyramid's face",
            [
                bearing(60.0, 0.3, 0.0),
                [0, 1, 2].map(|k| ray[k] - 0.3 * up[k]),
                bearing(60.0, 0.4, -0.5),
            ],
        ),
    ]
}

/// A pyramid with a face flush on the top across the lying pyramid's
/// ray, and one with a face on the lying pyramid's face from 60° to 80°,
/// off the ray, standing outside it.
#[must_use]
pub fn on_the_lying_faces() -> [[[f64; 3]; 3]; 2] {
    let [up, _, ray] = lying(0.0);
    let on = |a: f64, b: f64| [0, 1, 2].map(|k| a * ray[k] + b * up[k]);
    [
        [
            bearing(40.0, 0.5, 0.0),
            bearing(80.0, 0.5, 0.0),
            bearing(60.0, 0.4, 0.4),
        ],
        [on(0.3, 0.2), on(0.1, 0.4), bearing(100.0, 0.4, 0.3)],
    ]
}

/// A corner relative to [`MEET`]: radius `r` at `bearing` (degrees), `z`
/// above it.
#[must_use]
pub fn bearing(deg: f64, r: f64, z: f64) -> [f64; 3] {
    let (s, c) = geom_core::Real::sin_cos(deg.to_radians());
    [r * c, r * s, z]
}

/// A quadrilateral below [`MEET`] whose third corner lies `dent` off the
/// line between its neighbours (inwards where negative), so its cone's
/// edge there is reflex where `dent` is negative.
#[must_use]
pub fn near_flat(dent: f64) -> [[f64; 3]; 4] {
    let (c1, c3) = (bearing(100.0, 0.45, -0.5), bearing(140.0, 0.45, -0.5));
    let out = bearing(120.0, 1.0, 0.0);
    let c2 = [0, 1, 2].map(|k| 0.5 * (c1[k] + c3[k]) + dent * out[k]);
    [bearing(120.0, 0.15, -0.5), c1, c2, c3]
}

/// [`nest`] for any number of corners: each weighs its own 0.6 and the
/// rest 0.4 between them, scaled by `s`.
#[must_use]
pub fn nest_polygon(base: &[[f64; 3]], s: f64) -> Vec<[f64; 3]> {
    let n = base.len();
    (0..n)
        .map(|i| {
            [0, 1, 2].map(|k| {
                s * (0..n)
                    .map(|j| {
                        let w = if i == j { 0.6 } else { 0.4 / (n as f64 - 1.0) };
                        w * base[j][k]
                    })
                    .sum::<f64>()
            })
        })
        .collect()
}

/// The pyramid with its apex at [`MEET`] over the planar polygon `base`
/// (relative to it, convex or not), wound outward whichever way `base`
/// runs, placed by `pose` ([`posed_pyramid`]).
///
/// # Panics
///
/// Where the pyramid is not a finished body.
#[must_use]
#[allow(clippy::panic)]
pub fn apex_pyramid(base: &[[f64; 3]], pose: &Pose, tol: Tol) -> AtRestBody<f64> {
    apex_pyramid_kept(base, pose, tol)
        .unwrap_or_else(|e| panic!("a pyramid is not a finished body: {e:?}"))
}

/// [`apex_pyramid`], with the at-rest gate's refusal kept rather than
/// panicked on.
///
/// # Errors
///
/// The at-rest gate's findings.
pub fn apex_pyramid_kept(
    base: &[[f64; 3]],
    pose: &Pose,
    tol: Tol,
) -> Result<AtRestBody<f64>, crate::NotFinished> {
    posed_pyramid_kept::<f64>(&about_the_apex(base), MEET, pose, tol)
}

/// The corners `base` places about [`MEET`], in the order that winds the
/// pyramid on them outward.
pub(crate) fn about_the_apex(base: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let n = base.len();
    let (mut normal, mut centre) = ([0.0; 3], [0.0; 3]);
    for i in 0..n {
        let (a, b) = (base[i], base[(i + 1) % n]);
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
        for k in 0..3 {
            centre[k] += a[k] / n as f64;
        }
    }
    let mut at: Vec<[f64; 3]> = base
        .iter()
        .map(|q| [0, 1, 2].map(|k| MEET[k] + q[k]))
        .collect();
    if (0..3).map(|k| normal[k] * centre[k]).sum::<f64>() > 0.0 {
        at.reverse();
    }
    at
}

/// The ring of a [`posed_crown`] with a thin fin: two faces folded at
/// a short edge 1 mm long, risen 2° between corners 1e-4° apart, so a
/// reference halfway along one fin face lies on the other's plane
/// within the band and inside its sector. With its bottom
/// [`FIN_BOTTOM`] it lies inside the block `[1, 2] × [0.5, 1.5] ×
/// [0.3, 1.5]`.
#[must_use]
pub fn fin() -> Vec<[f64; 3]> {
    let sph = |az: f64, el: f64, l: f64| {
        let (sa, ca) = geom_core::Real::sin_cos(az.to_radians());
        let (se, ce) = geom_core::Real::sin_cos(el.to_radians());
        [l * ca * ce, l * sa * ce, l * se]
    };
    vec![
        sph(0.0, 0.0, 0.4),
        sph(5e-5, 2.0, 1e-3),
        sph(1e-4, 0.0, 0.4),
        sph(120.0, -15.0, 0.4),
        sph(240.0, 10.0, 0.4),
    ]
}

/// **The bottom of the [`fin`]'s crown** ([`posed_fin_crown`]), under
/// [`MEET`]. Seen from above, the fin's ring runs in to the short edge
/// and back out, so it is a slit polygon. No single-apex bottom fan over
/// it is a solid at the band. From off the slit's bearing, the fan's face
/// on a long fin edge leans across the slit and cuts through the faces
/// beyond. From on it, that face holds `MEET` within about `9e-10` of its
/// plane, so the census reads the fin's edges in band of it at ε `1e-9`.
/// So the lid closes the slit, and the bottom fans to the ring without
/// the slit's inner corner. That ring is star-shaped about this point, and
/// every bottom face stays a definite distance (far more than the band)
/// from the fin.
pub const FIN_BOTTOM: [f64; 3] = [0.0, 0.0, -0.6];

/// **The [`fin`]'s crown**, placed by `pose`: the ring fanned to
/// [`MEET`] on top, as [`posed_crown`] fans it, with the slit between
/// the two fin faces closed from above by one lid face over the slit's
/// three corners, so the fin is a thin ridge on the crown's top. The
/// bottom fans from [`FIN_BOTTOM`] to the ring without the slit's inner
/// corner, which every bottom face meets from inside.
///
/// # Panics
///
/// Where an Euler operator refuses, or the crown is not a finished body.
#[must_use]
pub fn posed_fin_crown(pose: &Pose, tol: Tol) -> AtRestBody<f64> {
    finished("the fin crown", fin_crown_body(pose, tol), tol)
}

/// [`posed_fin_crown`]'s body as built, before the at-rest gate.
///
/// # Panics
///
/// Where an Euler operator refuses.
#[must_use]
#[allow(clippy::unwrap_used)]
pub fn fin_crown_body(pose: &Pose, tol: Tol) -> Body<f64> {
    let ring = fin();
    let off = |q: [f64; 3]| pose.at([0, 1, 2].map(|k| MEET[k] + q[k]));
    let outer: Vec<_> = [0, 2, 3, 4].iter().map(|&k| ring[k]).collect();
    let (c0, c2) = (off(ring[0]), off(ring[2]));
    // A face that holds both mouth corners is pinned by that 7e-7 edge,
    // where Newell's centroid sum cancels to about 1e-11: it takes the
    // plane through its corner at `c0`, where its two edges meet square.
    let plane_of = |corners: &[Point3<f64>]| {
        let at = |q| corners.iter().position(|&p| p.equals_exactly(q));
        match (at(c0), at(c2)) {
            (Some(k), Some(_)) => {
                let n = corners.len();
                let (a, b) = (corners[(k + 1) % n], corners[(k + 2) % n]);
                let normal = (a - c0).cross(b - c0).normalize();
                // The edge from `c0`, which lies in the plane: a reference
                // the construction holds, not one picked off the axes.
                let u_ref = (a - c0).normalize();
                geom::Surface::Plane {
                    frame: geom::Frame::new(c0, normal, u_ref),
                }
            }
            _ => plane(corners, tol),
        }
    };
    let mut body = crown_faces(&outer, FIN_BOTTOM, pose, tol, plane_of);
    let vertex = |body: &Body<f64>, p: Point3<f64>| {
        body.vertices()
            .find(|(_, v)| body.get_point(v.point).is_some_and(|q| q.equals_exactly(p)))
            .map(|(k, _)| k)
            .unwrap()
    };
    let (top, c1) = (pose.at(MEET), off(ring[1]));
    let (m, v0, v2) = (vertex(&body, top), vertex(&body, c0), vertex(&body, c2));
    // The top face over the slit's mouth, `c0 c2 MEET`, and its corner at
    // MEET; the slit's inner corner goes in on a strut from MEET.
    let in_face = |body: &Body<f64>, from, to| {
        body.faces()
            .find_map(|(f, _)| body.find_half_edge(f, from, to).map(|h| (f, h)))
            .unwrap()
    };
    let (_, at) = [v0, v2]
        .into_iter()
        .map(|w| in_face(&body, m, w))
        .find(|&(f, _)| {
            body.find_half_edge(f, v0, v2).is_some() || body.find_half_edge(f, v2, v0).is_some()
        })
        .unwrap();
    let strut = body
        .mev(MevSite::Fan { he1: at, he2: at }, c1, line(top, c1), tol)
        .unwrap();
    let vc1 = strut.vertex;
    let face = |corners: &[Point3<f64>]| FaceSurface::New {
        surface: plane_of(corners),
        sense: geom_brep::FaceSense::ALONG,
    };
    // Two chords from the inner corner, to the mouth's corners, split
    // the mouth face into the two fin faces and the lid.
    for (w, p) in [(v0, c0), (v2, c2)] {
        let (he1, he2) = body
            .faces()
            .find_map(|(f, _)| Some((start_in(&body, f, vc1)?, start_in(&body, f, w)?)))
            .filter(|_| !is_edge(&body, vc1, w))
            .unwrap();
        body.mef(
            MefSite::Chords { he1, he2 },
            line(c1, p),
            face(&[c0, c2, c1]),
            tol,
        )
        .unwrap();
    }
    // Each face the strut and chords made takes the plane of its own
    // corners, in its loop's order.
    let faces: Vec<_> = body.faces().map(|(f, _)| f).collect();
    for f in faces {
        let corners = corners_of(&body, f);
        if corners.iter().any(|&p| p.equals_exactly(c1)) {
            body.set_face_surface(f, face(&corners)).unwrap();
        }
    }
    describe_as_intersections(&mut body, tol);
    body
}

/// Whether an edge joins `a` and `b`.
fn is_edge(body: &Body<f64>, a: crate::VertexKey, b: crate::VertexKey) -> bool {
    body.half_edges
        .iter()
        .any(|(h, he)| he.start == a && body.half_edge_end(h) == Some(b))
}

/// A half-edge of face `f`'s loops that starts at `v`.
fn start_in(body: &Body<f64>, f: crate::FaceKey, v: crate::VertexKey) -> Option<HalfEdgeKey> {
    body.half_edges
        .iter()
        .find(|(_, he)| {
            he.start == v && body.loops.get(he.parent_loop).is_some_and(|l| l.face == f)
        })
        .map(|(k, _)| k)
}

/// A face's outer loop's corners, in its order.
#[allow(clippy::unwrap_used, clippy::panic)]
fn corners_of(body: &Body<f64>, f: crate::FaceKey) -> Vec<Point3<f64>> {
    let LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(f).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("a crown face has a cycle");
    };
    body.loop_walk(first)
        .closed("loop", first)
        .into_iter()
        .map(|h| {
            let v = body
                .get_vertex(body.get_half_edge(h).unwrap().start)
                .unwrap();
            *body.get_point(v.point).unwrap()
        })
        .collect()
}

/// **A crown on [`MEET`]**: the solid between a fan of triangles from
/// `MEET` to the closed `ring` and a fan from `bottom` to it (both
/// relative to `MEET`), placed by `pose`. The ring runs counterclockwise
/// seen from above, and where it rises and falls about `MEET`, the
/// vertex there is a saddle: its edges to the risen corners are ridges,
/// and to the fallen ones valleys.
///
/// # Panics
///
/// Where an Euler operator refuses, or the crown is not a finished body.
#[must_use]
pub fn posed_crown(ring: &[[f64; 3]], bottom: [f64; 3], pose: &Pose, tol: Tol) -> AtRestBody<f64> {
    finished("a crown", crown_body(ring, bottom, pose, tol), tol)
}

/// [`posed_crown`], with the at-rest gate's refusal kept rather than
/// panicked on.
///
/// # Errors
///
/// The at-rest gate's findings.
///
/// # Panics
///
/// Where an Euler operator refuses.
pub fn posed_crown_kept(
    ring: &[[f64; 3]],
    bottom: [f64; 3],
    pose: &Pose,
    tol: Tol,
) -> Result<AtRestBody<f64>, crate::NotFinished> {
    crate::finish(crate::Built::of(crown_body(ring, bottom, pose, tol)), tol)
}

/// [`posed_crown`]'s body as built, before the at-rest gate.
///
/// # Panics
///
/// Where an Euler operator refuses.
#[must_use]
pub fn crown_body(ring: &[[f64; 3]], bottom: [f64; 3], pose: &Pose, tol: Tol) -> Body<f64> {
    let mut body = crown_faces(ring, bottom, pose, tol, |corners| plane(corners, tol));
    describe_as_intersections(&mut body, tol);
    body
}

/// [`crown_body`]'s faces, each on the plane `plane_of` gives its
/// outward-ordered corners, its edges not yet described as their faces'
/// intersections.
#[allow(clippy::unwrap_used)]
fn crown_faces(
    ring: &[[f64; 3]],
    bottom: [f64; 3],
    pose: &Pose,
    tol: Tol,
    plane_of: impl Fn(&[Point3<f64>]) -> geom::Surface<f64>,
) -> Body<f64> {
    let n = ring.len();
    assert!(n >= 3, "a crown needs at least three ring corners");
    let off = |q: [f64; 3]| pose.at([0, 1, 2].map(|k| MEET[k] + q[k]));
    let c: Vec<_> = ring.iter().map(|&q| off(q)).collect();
    let (top, low) = (pose.at(MEET), off(bottom));
    let face = |corners: &[Point3<f64>]| FaceSurface::New {
        surface: plane_of(corners),
        sense: geom_brep::FaceSense::ALONG,
    };
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(c[0], geom_brep::FaceSense::ALONG).unwrap();
    let mut v = vec![seed.vertex];
    let first = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            c[1],
            line(c[0], c[1]),
            tol,
        )
        .unwrap();
    v.push(first.vertex);
    let mut last = first;
    for i in 2..n {
        let at = last.he_minus;
        last = body
            .mev(
                MevSite::Fan { he1: at, he2: at },
                c[i],
                line(c[i - 1], c[i]),
                tol,
            )
            .unwrap();
        v.push(last.vertex);
    }
    // The ring closed: the seed face runs it counterclockwise from above
    // and takes the fan from `MEET`; the new face runs it back and takes
    // the fan from `bottom`. Each takes its surface once it is a triangle.
    let he = |body: &Body<f64>, f, a: usize, b: usize| body.find_half_edge(f, v[a], v[b]).unwrap();
    let closing = MefSite::Chords {
        he1: he(&body, seed.face, n - 1, n - 2),
        he2: he(&body, seed.face, 0, 1),
    };
    let under = body
        .mef(closing, line(c[n - 1], c[0]), face(&[low, c[1], c[0]]), tol)
        .unwrap()
        .face;
    for (f, apex, order) in [
        (seed.face, top, (1..n).collect::<Vec<_>>()),
        (under, low, (1..n).rev().collect()),
    ] {
        let (from, to) = if f == seed.face { (0, 1) } else { (0, n - 1) };
        let at = he(&body, f, from, to);
        let strut = body
            .mev(
                MevSite::Fan { he1: at, he2: at },
                apex,
                line(c[0], apex),
                tol,
            )
            .unwrap();
        let mut he1 = strut.he_minus;
        for k in order {
            let (next, prev) = if f == seed.face {
                ((k + 1) % n, k - 1)
            } else {
                (k - 1, (k + 1) % n)
            };
            let he2 = he(&body, f, k, next);
            let side = body
                .mef(
                    MefSite::Chords { he1, he2 },
                    line(apex, c[k]),
                    face(&[c[prev], c[k], apex]),
                    tol,
                )
                .unwrap();
            he1 = side.he_plus;
        }
        let rest = if f == seed.face {
            [c[n - 1], c[0], apex]
        } else {
            [c[1], c[0], apex]
        };
        body.set_face_surface(f, face(&rest)).unwrap();
    }
    body
}

/// Boxes `[x, y, z]` placed by `pose`, as the solids of one body, built
/// under the caller's `tol`: where two touch, the body holds its own
/// contact there.
pub fn posed_boxes(
    what: &str,
    boxes: &[[(f64, f64); 3]],
    pose: &Pose,
    tol: Tol,
) -> AtRestBody<f64> {
    let mut body = Body::<f64>::new();
    for &[(x0, x1), (y0, y1), z] in boxes {
        prism_ops(
            &mut body,
            &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
            z,
            |x, y, z| pose.at([x, y, z]),
            FaceGeometry::Certified,
            tol,
        );
    }
    describe_as_intersections(&mut body, tol);
    finished(what, body, tol)
}

/// Review: [`posed_boxes`] over any footprints (counterclockwise) and
/// heights, the gate's refusal kept.
#[cfg(test)]
pub(crate) fn review_prisms(
    prisms: &[(Vec<(f64, f64)>, (f64, f64))],
    pose: &Pose,
    tol: Tol,
) -> Result<AtRestBody<f64>, crate::NotFinished> {
    let mut body = Body::<f64>::new();
    for (foot, z) in prisms {
        prism_ops(
            &mut body,
            foot,
            *z,
            |x, y, z| pose.at([x, y, z]),
            FaceGeometry::Certified,
            tol,
        );
    }
    describe_as_intersections(&mut body, tol);
    <f64 as crate::AtRestPolicy>::finish(crate::Built::of(body), tol)
}

#[cfg(test)]
mod tests {
    use super::corner_sweep;
    use geom_core::{Point3, Vec3};
    use std::f64::consts::TAU;

    /// **A corner whose edges leave along one direction is a slit's tip,
    /// a full turn, inside the face, and refused as a spur's outside
    /// it.** The square `[0, 2]²` runs out along `y = 1` from its side
    /// `x = 0`: to `(1, 1)` inside it, a slit, and to `(−1, 1)` outside
    /// it, a spur. Read as a ring the two swap. An ordinary corner of the
    /// square sweeps a quarter turn.
    #[test]
    fn a_tip_inside_the_face_is_a_full_turn_and_one_outside_it_refuses() {
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let frame = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)];
        let cycle = |tip: f64| {
            vec![
                p(0.0, 0.0),
                p(2.0, 0.0),
                p(2.0, 2.0),
                p(0.0, 2.0),
                p(0.0, 1.0),
                p(tip, 1.0),
                p(0.0, 1.0),
            ]
        };
        let (slit, spur) = (cycle(1.0), cycle(-1.0));
        assert_eq!(
            corner_sweep(&slit, 5, frame, false).map(|c| c.1),
            Ok(TAU),
            "the slit's tip"
        );
        assert!(
            corner_sweep(&spur, 5, frame, false).is_err(),
            "the spur's tip"
        );
        assert!(
            corner_sweep(&slit, 5, frame, true).is_err(),
            "the slit's tip, read as a ring"
        );
        assert_eq!(
            corner_sweep(&spur, 5, frame, true).map(|c| c.1),
            Ok(TAU),
            "the spur's tip, read as a ring"
        );
        let quarter = corner_sweep(&slit, 1, frame, false).map(|c| c.1);
        assert!(
            quarter.is_ok_and(|q| (q - TAU / 4.0).abs() < 1e-12),
            "a corner of the square: {quarter:?}"
        );
    }
}
