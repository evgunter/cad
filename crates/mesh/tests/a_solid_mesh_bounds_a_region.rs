//! **Whether a solid's mesh bounds a region** (`crates/mesh/README.md`
//! `[mesh.boundary]`), read by `mesh::read_bounds` on hand-built meshes:
//! each condition failing, each kind of touch passing, the crossings and
//! doubled sheets that must fail, and solids read apart.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Point3;
use mesh::{BoundaryFailure, FacePatch, Mesh, read_bounds};
use slotmap::KeyData;
use topo::{FaceKey, SolidKey};

/// Triangles in the making, each part its own patch.
#[derive(Default)]
struct Soup {
    positions: Vec<[f64; 3]>,
    parts: Vec<(SolidKey, Vec<[u32; 3]>)>,
}

fn solid(n: u64) -> SolidKey {
    SolidKey::from(KeyData::from_ffi(n))
}

impl Soup {
    fn at(&mut self, p: [f64; 3]) -> u32 {
        self.positions.push(p);
        u32::try_from(self.positions.len() - 1).unwrap()
    }

    /// A convex solid from its corners and its triangles, each wound
    /// outward: away from the corners' centroid.
    fn convex(&mut self, s: SolidKey, corners: &[[f64; 3]], tris: &[[usize; 3]]) {
        #[allow(clippy::cast_precision_loss)]
        let n = corners.len() as f64;
        let c = (0..3)
            .map(|i| corners.iter().map(|p| p[i]).sum::<f64>() / n)
            .collect::<Vec<_>>();
        let ids: Vec<u32> = corners.iter().map(|&p| self.at(p)).collect();
        let tris = tris
            .iter()
            .map(|&[a, b, d]| {
                let (pa, pb, pd) = (corners[a], corners[b], corners[d]);
                let u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
                let v = [pd[0] - pa[0], pd[1] - pa[1], pd[2] - pa[2]];
                let nrm = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                let out = (0..3).map(|i| nrm[i] * (pa[i] - c[i])).sum::<f64>();
                if out > 0.0 {
                    [ids[a], ids[b], ids[d]]
                } else {
                    [ids[a], ids[d], ids[b]]
                }
            })
            .collect();
        self.parts.push((s, tris));
    }

    /// A box, two triangles a side.
    fn cube(&mut self, s: SolidKey, lo: [f64; 3], hi: [f64; 3]) {
        let corners: Vec<[f64; 3]> = (0..8)
            .map(|i| {
                [
                    if i & 1 == 0 { lo[0] } else { hi[0] },
                    if i & 2 == 0 { lo[1] } else { hi[1] },
                    if i & 4 == 0 { lo[2] } else { hi[2] },
                ]
            })
            .collect();
        self.convex(s, &corners, &BOX);
    }

    /// The last part, wound the other way.
    fn flip_last(&mut self) {
        for t in &mut self.parts.last_mut().unwrap().1 {
            t.swap(1, 2);
        }
    }

    fn mesh(&self) -> Mesh {
        Mesh {
            positions: self
                .positions
                .iter()
                .map(|p| Point3::new(p[0], p[1], p[2]))
                .collect(),
            patches: self
                .parts
                .iter()
                .enumerate()
                .map(|(i, (s, triangles))| FacePatch {
                    face: FaceKey::from(KeyData::from_ffi(u64::try_from(i).unwrap() + 1)),
                    solid: *s,
                    triangles: triangles.clone(),
                })
                .collect(),
            boundaries: Vec::new(),
            chordal: 0.25,
        }
    }
}

/// A box's sides, by corner `x + 2y + 4z`.
const BOX: [[usize; 3]; 12] = [
    [0, 2, 1],
    [1, 2, 3],
    [4, 5, 6],
    [5, 7, 6],
    [0, 1, 4],
    [1, 5, 4],
    [2, 6, 3],
    [3, 6, 7],
    [0, 4, 2],
    [2, 4, 6],
    [1, 3, 5],
    [3, 7, 5],
];

fn unit(s: &mut Soup) {
    s.cube(solid(1), [0.0; 3], [1.0; 3]);
}

fn failure(m: &Mesh) -> BoundaryFailure {
    read_bounds(m).expect_err("the read refuses").failure
}

fn winding(m: &Mesh) -> i64 {
    match failure(m) {
        BoundaryFailure::Winding { winding, .. } => winding,
        other => panic!("not a winding: {other:?}"),
    }
}

/// **A box bounds a region**, and so does one at a placement where
/// every coordinate's rounding differs.
#[test]
fn a_box_bounds_a_region() {
    let mut s = Soup::default();
    unit(&mut s);
    assert!(read_bounds(&s.mesh()).is_ok(), "the unit box");
    let mut s = Soup::default();
    s.cube(solid(1), [1e3 + 0.1, -7.3, 0.3], [1e3 + 0.4, -7.2, 0.31]);
    assert!(read_bounds(&s.mesh()).is_ok(), "a small box far out");
}

/// **(a) alone**: a box whose top has a corner on its edge with the
/// front, which the front does not have. Every point still winds 0 or 1
/// and every side is right, but the edge is used twice one way (through
/// the corner) and once the other.
#[test]
fn an_edge_used_more_often_one_way_fails_alone() {
    let mut s = Soup::default();
    let c: Vec<[f64; 3]> = (0..8)
        .map(|i| {
            [
                f64::from(i & 1),
                f64::from((i >> 1) & 1),
                f64::from((i >> 2) & 1),
            ]
        })
        .chain([[0.5, 0.0, 1.0]])
        .collect();
    let mut tris: Vec<[usize; 3]> = BOX
        .iter()
        .copied()
        .filter(|t| *t != [4, 5, 6] && *t != [5, 7, 6])
        .collect();
    tris.extend([[4, 8, 6], [8, 7, 6], [8, 5, 7]]);
    s.convex(solid(1), &c, &tris);
    match failure(&s.mesh()) {
        BoundaryFailure::Edge {
            from,
            to,
            forward,
            backward,
            ..
        } => {
            for end in [from, to] {
                assert_eq!(
                    (end[1], end[2]),
                    (0.0, 1.0),
                    "on the front's top edge: {end:?}"
                );
            }
            assert_eq!(forward + backward, 1, "used once");
        }
        other => panic!("not the edge: {other:?}"),
    }
}

/// **(b)**: a box inside another, both wound outward: inside the inner
/// one the mesh winds 2. (It cannot fail alone: where (c) holds on every
/// triangle, every point off the mesh borders a triangle's side and
/// winds 0 or 1.) Here (c) fails too, the inner box winding 2 behind and
/// 1 in front, and the read names the winding: a class whose front is not
/// 0 is refused as `Winding`, never as `Side`.
#[test]
fn a_point_winding_two_fails() {
    let mut s = Soup::default();
    unit(&mut s);
    s.cube(solid(1), [0.25; 3], [0.75; 3]);
    assert_eq!(winding(&s.mesh()), 2);
}

/// **(c) alone**: a square counted twice, once each way. Every edge is
/// balanced and every point winds 0, but along the square the mesh winds
/// 0 on both sides.
#[test]
fn a_sheet_counted_twice_each_way_fails_alone() {
    let mut s = Soup::default();
    let sq = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
    ];
    let ids: Vec<u32> = sq.iter().map(|&p| s.at(p)).collect();
    s.parts.push((
        solid(1),
        vec![
            [ids[0], ids[1], ids[2]],
            [ids[1], ids[3], ids[2]],
            [ids[0], ids[2], ids[1]],
            [ids[1], ids[2], ids[3]],
        ],
    ));
    match failure(&s.mesh()) {
        BoundaryFailure::Side { behind, front, .. } => assert_eq!((behind, front), (0, 0)),
        other => panic!("not a side: {other:?}"),
    }
}

/// **Inside out**: a box wound inward winds −1 inside.
#[test]
fn a_box_turned_inside_out_fails() {
    let mut s = Soup::default();
    unit(&mut s);
    s.flip_last();
    assert_eq!(winding(&s.mesh()), -1);
}

/// **A sheet counted twice, wound alike**: one box twice over.
#[test]
fn a_box_counted_twice_fails() {
    let mut s = Soup::default();
    unit(&mut s);
    unit(&mut s);
    assert_eq!(winding(&s.mesh()), 2);
}

/// **Two sheets that cross**, while every volume sum stays positive: two
/// boxes overlapping in one solid. Each box's signed volume is 1, the
/// mesh's 2, and inside both the mesh winds 2.
#[test]
fn a_crossing_with_positive_volumes_fails() {
    let mut s = Soup::default();
    unit(&mut s);
    s.cube(solid(1), [0.5, 0.25, 0.25], [1.5, 0.75, 1.25]);
    let m = s.mesh();
    assert!(
        mesh::validate::signed_volume(&m) > 1.2,
        "positive, and more than either box"
    );
    assert_eq!(winding(&m), 2);
}

/// **A rod through a box**: the rod's sides pierce two of the box's.
#[test]
fn a_rod_piercing_a_box_fails() {
    let mut s = Soup::default();
    unit(&mut s);
    s.cube(solid(1), [-0.5, 0.4, 0.4], [1.5, 0.6, 0.6]);
    assert_eq!(winding(&s.mesh()), 2);
}

/// **Touches pass**: two boxes meeting along an edge (four triangles on
/// one edge), at a corner, and along a stretch of line across a face
/// (a wedge standing on its edge on a box's top, across the top's
/// diagonal).
#[test]
fn touches_along_a_line_or_at_a_point_pass() {
    let mut s = Soup::default();
    unit(&mut s);
    s.cube(solid(1), [1.0, 1.0, 0.0], [2.0, 2.0, 1.0]);
    assert!(read_bounds(&s.mesh()).is_ok(), "four triangles on one edge");

    let mut s = Soup::default();
    unit(&mut s);
    s.cube(solid(1), [1.0; 3], [2.0; 3]);
    assert!(read_bounds(&s.mesh()).is_ok(), "two boxes at a corner");

    let mut s = Soup::default();
    unit(&mut s);
    wedge(
        &mut s,
        solid(1),
        [[0.3, 1.0], [0.5, 1.5], [0.1, 1.5]],
        0.2,
        0.8,
    );
    assert!(
        read_bounds(&s.mesh()).is_ok(),
        "a wedge on its edge across the top"
    );

    // The same wedge sunk into the top by a little crosses it.
    let mut s = Soup::default();
    unit(&mut s);
    wedge(
        &mut s,
        solid(1),
        [[0.3, 0.99], [0.5, 1.5], [0.1, 1.5]],
        0.2,
        0.8,
    );
    assert_eq!(winding(&s.mesh()), 2, "sunk, it crosses the top");
}

/// A prism over `y ∈ [y0, y1]` of the triangle `xz` in the xz-plane.
fn wedge(s: &mut Soup, k: SolidKey, xz: [[f64; 2]; 3], y0: f64, y1: f64) {
    let corners: Vec<[f64; 3]> = [y0, y1]
        .iter()
        .flat_map(|&y| xz.iter().map(move |p| [p[0], y, p[1]]))
        .collect();
    s.convex(
        k,
        &corners,
        &[
            [0, 1, 2],
            [3, 4, 5],
            [0, 1, 4],
            [0, 4, 3],
            [1, 2, 5],
            [1, 5, 4],
            [2, 0, 3],
            [2, 3, 5],
        ],
    );
}

/// **A cusp**: two wedges about one edge, a hair apart in angle, each
/// touching the other only along it.
#[test]
fn a_cusp_along_an_edge_passes() {
    let mut s = Soup::default();
    let a = 1e-3;
    wedge(
        &mut s,
        solid(1),
        [[0.0, 0.0], [1.0, 0.0], [1.0, a]],
        0.0,
        1.0,
    );
    wedge(
        &mut s,
        solid(1),
        [[0.0, 0.0], [1.0, 2.0 * a], [1.0, 3.0 * a]],
        0.0,
        1.0,
    );
    assert!(
        read_bounds(&s.mesh()).is_ok(),
        "two wedges a hair apart at an edge"
    );
    // Closer than f32 tells apart, the two inner faces are one sheet
    // counted twice.
    let mut s = Soup::default();
    wedge(
        &mut s,
        solid(1),
        [[0.0, 0.0], [1.0, 0.0], [1.0, a]],
        0.0,
        1.0,
    );
    wedge(
        &mut s,
        solid(1),
        [[0.0, 0.0], [1.0, a + 1e-12], [1.0, 3.0 * a]],
        0.0,
        1.0,
    );
    match failure(&s.mesh()) {
        BoundaryFailure::Side { behind, front, .. } => {
            assert_eq!(
                (behind, front),
                (1, 1),
                "material on both sides of the shared face"
            );
        }
        other => panic!("not a side: {other:?}"),
    }
}

/// **f32 narrows triangles onto a line or a point**: a box whose top has
/// a corner `m` beside its front edge, the front closed by the sliver
/// between that edge and `m`. A coordinate from a corner, `m` is that
/// corner in f32 (two corners of the sliver and of a top triangle at one
/// coordinate); just off the edge's middle, it is on the edge (the
/// sliver's three corners on one line). Both pass, and so does `m` far
/// enough off the edge to stay off it.
#[test]
fn triangles_narrowed_onto_a_line_or_a_point_pass() {
    for (q, what) in [
        ([1e-9, 0.0, 1.0], "a corner onto a corner"),
        ([0.5, 0.0, 1.0 + 1e-12], "a corner onto an edge"),
        ([0.5, 0.0, 1.0 + 1e-3], "a corner off the edge"),
    ] {
        let mut s = Soup::default();
        let ids: Vec<u32> = (0..8)
            .map(|i| {
                s.at([
                    f64::from(i & 1),
                    f64::from((i >> 1) & 1),
                    f64::from((i >> 2) & 1),
                ])
            })
            .collect();
        let m = s.at(q);
        let mut tris: Vec<[u32; 3]> = BOX
            .iter()
            .filter(|t| **t != [4, 5, 6])
            .map(|t| t.map(|v| ids[v]))
            .collect();
        tris.extend([
            [ids[4], m, ids[6]],
            [m, ids[5], ids[6]],
            [ids[4], ids[5], m],
        ]);
        s.parts.push((solid(1), tris));
        let mesh = s.mesh();
        assert_eq!(
            mesh::validate::check_mesh(&mesh),
            Ok(()),
            "{what}: closed by ids"
        );
        assert!(read_bounds(&mesh).is_ok(), "{what}");
    }
}

/// **Solids are read apart**: two boxes overlapping, each its own solid,
/// pass; the same two in one solid fail.
#[test]
fn solids_that_overlap_are_read_apart() {
    let mut s = Soup::default();
    unit(&mut s);
    s.cube(solid(2), [0.5; 3], [1.5; 3]);
    assert!(read_bounds(&s.mesh()).is_ok(), "two solids overlapping");
    let mut s = Soup::default();
    unit(&mut s);
    s.cube(solid(1), [0.5; 3], [1.5; 3]);
    let refusal = read_bounds(&s.mesh()).expect_err("one solid crossing itself");
    assert_eq!(refusal.solid, solid(1));
    assert_eq!(refusal.chordal, 0.25, "it names δ");
    assert!(
        refusal
            .to_string()
            .ends_with("a finer δ may separate the faces"),
        "{refusal}"
    );
}

/// **A corrupt mesh is refused before anything is read**: an index past
/// the positions, and a position no `f32` holds.
#[test]
fn a_mesh_no_file_can_hold_is_refused() {
    let mut s = Soup::default();
    unit(&mut s);
    let mut m = s.mesh();
    m.patches[0].triangles[3][1] = 99;
    assert_eq!(failure(&m), BoundaryFailure::IndexOutOfRange { index: 99 });
    let mut m = s.mesh();
    m.positions[2] = Point3::new(1e39, 0.0, 0.0);
    assert_eq!(failure(&m), BoundaryFailure::NotFinite { index: 2 });
}

/// `(x, y, z) → (x + F·y + F·z, y + F·z, z)`, `F = 400 001`, then
/// `y += x` and `z += x + y`: determinant 1, so every orientation of four
/// corners is what it was, and no plane of the mesh stays along an axis.
/// On integer corners under 8 the images are integers under 2²⁴, held
/// exactly by f32, and their differences are about 2²², so a
/// determinant's products are near 2⁶⁶ while the determinant itself is a
/// handful of units: no rounded evaluation tells its sign, and the read's
/// exact arm decides each one.
fn sheared(s: &mut Soup) {
    const F: f64 = 400_001.0;
    for p in &mut s.positions {
        let x = p[0] + F * p[1] + F * p[2];
        let y = p[1] + F * p[2] + x;
        let z = p[2] + x + y;
        *p = [x, y, z];
    }
}

/// **A touch and a crossing only exact arithmetic tells apart**: a wedge
/// standing on its edge across a box's top, and the same wedge sunk by
/// one unit, both sheared so that the orientations deciding them are a
/// few units against products near 2⁶⁸.
#[test]
fn a_touch_and_a_crossing_only_exact_arithmetic_tells_apart() {
    for (apex, touch) in [(4.0, true), (3.0, false)] {
        let mut s = Soup::default();
        s.cube(solid(1), [0.0; 3], [4.0; 3]);
        wedge(
            &mut s,
            solid(1),
            [[2.0, apex], [4.0, 6.0], [0.0, 6.0]],
            1.0,
            3.0,
        );
        sheared(&mut s);
        let m = s.mesh();
        if touch {
            assert!(read_bounds(&m).is_ok(), "the sheared touch passes");
        } else {
            assert_eq!(
                winding(&m),
                2,
                "sunk by one, the sheared wedge crosses the top"
            );
        }
    }
}

/// **−0 is matched with 0**, as a reader of the file matches them: a box
/// one of whose corners is named twice, once at `(0, 0, 0)` and once at
/// `(−0, 0, 0)`. By index its edges there are each used once; by
/// coordinate they balance.
#[test]
fn a_corner_at_minus_zero_is_the_corner_at_zero() {
    let mut s = Soup::default();
    unit(&mut s);
    let minus = s.at([-0.0, 0.0, 0.0]);
    let tris = &mut s.parts[0].1;
    let first = tris.iter().position(|t| t.contains(&0)).unwrap();
    for v in &mut tris[first] {
        if *v == 0 {
            *v = minus;
        }
    }
    let m = s.mesh();
    assert!(
        mesh::validate::check_mesh(&m).is_err(),
        "by index the corner is two"
    );
    assert!(read_bounds(&m).is_ok(), "by coordinate it is one");
}

/// **A cavity passes**: a box with a box-shaped void, the void's sides
/// wound inward, and an island box inside the void.
#[test]
fn a_cavity_passes() {
    let mut s = Soup::default();
    s.cube(solid(1), [0.0; 3], [9.0; 3]);
    s.cube(solid(1), [2.0; 3], [7.0; 3]);
    s.flip_last();
    assert!(read_bounds(&s.mesh()).is_ok(), "a box with a void");
    s.cube(solid(1), [4.0; 3], [5.0; 3]);
    assert!(read_bounds(&s.mesh()).is_ok(), "and an island in the void");
}

/// **Two components sharing an area of a plane are refused**: a box
/// standing on another, face to face. The shared square is material on
/// both sides, and the clause licenses touches along a line or at a
/// point only.
#[test]
fn two_boxes_face_to_face_are_refused() {
    for hi in [[1.0, 1.0, 2.0], [0.75, 0.75, 2.0]] {
        let mut s = Soup::default();
        unit(&mut s);
        s.cube(solid(1), [0.25, 0.25, 1.0], hi);
        match failure(&s.mesh()) {
            BoundaryFailure::Side { behind, front, .. } => {
                assert_eq!(
                    (behind, front),
                    (1, 1),
                    "material on both sides of the shared face"
                );
            }
            other => panic!("not a side: {other:?}"),
        }
    }
}

/// **The point a class is read from is kept off every other triangle**: a
/// tetrahedron whose apex touches a box's top at the very point the read
/// would first choose on the box's first triangle (its corners' centroid,
/// `(1, 1, 1)`). From there the ray up leaves into the tetrahedron, not
/// into what borders the box; from any other point of the triangle it
/// does not. A touch at a point, so the mesh passes.
#[test]
fn a_class_is_read_from_a_point_on_no_other_triangle() {
    let mut s = Soup::default();
    let corners: Vec<[f64; 3]> = (0..8)
        .map(|i| {
            [
                3.0 * f64::from(i & 1),
                3.0 * f64::from((i >> 1) & 1),
                f64::from((i >> 2) & 1),
            ]
        })
        .collect();
    // The top's triangle (0, 0, 1), (3, 0, 1), (0, 3, 1) first.
    let mut order = vec![[4, 5, 6]];
    order.extend(BOX.iter().copied().filter(|t| *t != [4, 5, 6]));
    s.convex(solid(1), &corners, &order);
    s.convex(
        solid(1),
        &[
            [1.0, 1.0, 1.0],
            [0.5, 0.5, 2.0],
            [1.5, 0.5, 2.0],
            [1.0, 1.5, 2.0],
        ],
        &[[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]],
    );
    assert!(
        read_bounds(&s.mesh()).is_ok(),
        "a tetrahedron's apex on the top"
    );
}

/// **f32 narrowing can turn a touch into a crossing**: a tetrahedron whose
/// face lies on `x + y + z = 3`, and another whose corner touches that
/// face at `(1, 1, 1)` from outside. At scale 1 it is a touch at a point
/// and passes. At scale 0.1 each coordinate rounds apart in f32: the
/// corner `3·f32(0.1)` sums below the face's `f32(0.3)`, so it pokes into
/// the first tetrahedron, and points beside it wind 2. The clause's
/// "narrowing can bring two triangles to touch" does not cover this, and
/// the refusal's "a finer δ may separate the faces" is not true of it
/// (`work/tesslane/f32-narrowing-can-turn-a-touch-into-a-crossing.md`).
#[test]
fn f32_narrowing_turns_a_touch_at_a_point_into_a_crossing() {
    let soup = |k: f64| {
        let mut s = Soup::default();
        let at = |p: [f64; 3]| p.map(|c| c * k);
        s.convex(
            solid(1),
            &[
                [0.0, 0.0, 0.0],
                [3.0, 0.0, 0.0],
                [0.0, 3.0, 0.0],
                [0.0, 0.0, 3.0],
            ]
            .map(at),
            &[[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]],
        );
        s.convex(
            solid(1),
            &[
                [1.0, 1.0, 1.0],
                [3.0, 3.0, 1.0],
                [1.0, 3.0, 3.0],
                [3.0, 1.0, 3.0],
            ]
            .map(at),
            &[[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]],
        );
        s.mesh()
    };
    assert!(
        read_bounds(&soup(1.0)).is_ok(),
        "at scale 1, a touch at a point"
    );
    assert_eq!(
        winding(&soup(0.1)),
        2,
        "at scale 0.1, narrowed into a crossing"
    );
}

/// **A refusal says where at every scale the read takes**: two boxes
/// crossing in one solid, on integer corners scaled by `8 · 2⁻¹⁴⁹`
/// (1.12e-44, f32's subnormals, where every coordinate is still exact).
/// The scale multiplies every predicate the read takes by a positive
/// power, so it names the same failure, its `at` the unscaled one scaled.
#[test]
fn a_refusal_says_where_at_subnormal_scale() {
    let soup = |k: f64| {
        let mut s = Soup::default();
        s.cube(solid(1), [0.0; 3], [2.0 * k; 3]);
        s.cube(solid(1), [k, 0.0, 0.0], [3.0 * k, 2.0 * k, 2.0 * k]);
        s.mesh()
    };
    let at_of = |m: &Mesh| match failure(m) {
        BoundaryFailure::Winding { at, winding, faces } => (at, winding, faces),
        other => panic!("not a winding: {other:?}"),
    };
    let k = 8.0 * 2f64.powi(-149);
    let (at, winding, faces) = at_of(&soup(1.0));
    let (tiny, tiny_winding, tiny_faces) = at_of(&soup(k));
    assert_eq!(
        (tiny_winding, &tiny_faces),
        (winding, &faces),
        "the same failure"
    );
    for i in 0..3 {
        assert!(
            (tiny[i] - at[i] * k).abs() <= 1e-9 * at[i].abs().max(1.0) * k,
            "`at` scales with the mesh: {tiny:?} against {at:?}·{k:e}"
        );
        assert!((0.0..=3.0 * k).contains(&tiny[i]), "on the mesh: {tiny:?}");
    }
    // At scales that are no power of two the corners round apart, and the
    // read still names a point among them: these each named one near
    // 1e-26 when the read chose its candidates by a float about the point.
    for k in [1.12e-44, 1e-40, 3e-42, 5.0 * 2f64.powi(-149)] {
        let mut s = Soup::default();
        s.cube(solid(1), [0.0; 3], [k; 3]);
        s.cube(
            solid(1),
            [0.5 * k, 0.25 * k, 0.25 * k],
            [1.5 * k, 0.75 * k, 1.25 * k],
        );
        let (at, w, _) = at_of(&s.mesh());
        assert_eq!(w, 2, "scale {k:e}: the crossing winds 2");
        assert!(
            at.iter()
                .all(|&c| (0.0..=1.5 * k * (1.0 + 1e-6)).contains(&c)),
            "scale {k:e}: `at` {at:?} lies among the corners"
        );
    }
}
