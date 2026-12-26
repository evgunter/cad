//! The pick door's band order and its box cull, pinned THROUGH
//! [`editor_core::pick_face`] — over real targets, real tables and the
//! real traversal, never a restatement of it.
//!
//! A row that restates the walk pins the restatement: a mutant in
//! `pick.rs` has to be able to red these. Each row here therefore builds
//! a mesh, indexes it and asks the public door.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]

test_utils::gated_to![
    "crates/editor-core/src/resolve/",
    "crates/editor-core/src/test_support.rs",
    "crates/bvh/src/",
    "crates/editor-core/tests/fixture/",
];

use crate::fixture;

use bvh::Ray;
use editor_core::resolve::{Mark, mark_in_front, ray_triangle};
use editor_core::test_support::down_from;
use editor_core::{
    CancelToken, EvalOptions, Evaluation, HitTestError, Node, PickHit, PickTarget, ProfileDoc,
    RecipeNodeId, ValuePayload, pick_face, resolve::MeshPick,
};
use fixture::{insert, len, on_frame};
use geom_core::test_support::rigid;
use geom_core::{Affine3, Point3, RigidMotion, Tol, Tolerance, Vec3};
use mesh::Mesh;

// ---------------------------------------------------------------
// The fixture: a cube's evaluation, whose patches lend their face
// keys to the triangles a row wants indexed.
// ---------------------------------------------------------------

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    editor_core::test_support::evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn cube(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    )
}

fn mesh_of(ev: &Evaluation<f64>, node: RecipeNodeId) -> Mesh {
    let body: &topo::AtRestBody<f64> = match &ev.value(node).expect("extrude evaluates").payload {
        ValuePayload::Body(b) => b.holding().at_f64(),
        other => panic!("extrude payload is a body, got {}", other.kind_name()),
    };
    mesh::tessellate(body, 0.1, Tol::witness()).expect("box tessellates")
}

/// A mesh carrying `tris` as one triangle per patch, under the first
/// patches' face keys of `base`, so [`pick_face`] names the winner
/// through the real tables. `MeshPick` copies geometry out, so the
/// index is exactly these triangles.
fn mesh_over(base: &Mesh, tris: &[[Point3<f64>; 3]], first_patch: usize) -> Mesh {
    let mut positions = Vec::new();
    let mut patches = Vec::new();
    for (i, tri) in tris.iter().enumerate() {
        let k = positions.len() as u32;
        positions.extend_from_slice(tri);
        let mut patch = base.patches[first_patch + i].clone();
        patch.triangles = vec![[k, k + 1, k + 2]];
        patches.push(patch);
    }
    Mesh {
        positions,
        patches,
        boundaries: Vec::new(),
        chordal: base.chordal,
    }
}

/// The door over a set of triangles, one target per group.
struct Door {
    ev: Evaluation<f64>,
    node: RecipeNodeId,
    base: Mesh,
}

impl Door {
    fn new(name: &str) -> Self {
        let doc = ProfileDoc::empty_derived(name, Tol::witness());
        let (doc, node) = cube(doc);
        let ev = run(&doc);
        let base = mesh_of(&ev, node);
        Self { ev, node, base }
    }

    /// `pick_face` over one target per group of triangles, in the
    /// order given, where the door ANSWERS. Each target's triangles
    /// are carried under the face keys starting at `first_patch[i]`,
    /// so two targets can hold the SAME triangle under DIFFERENT
    /// faces — and one target's triangles can be spread over several.
    fn ask_from(
        &self,
        groups: &[&[[Point3<f64>; 3]]],
        first_patch: &[usize],
        ray: &Ray,
    ) -> PickHit {
        self.raw(groups, first_patch, ray)
            .expect("no error")
            .expect("a hit")
    }

    /// [`Door::ask_from`] where the door REFUSES: the tied faces'
    /// hits, in the order the refusal lists them.
    fn tied(
        &self,
        groups: &[&[[Point3<f64>; 3]]],
        first_patch: &[usize],
        ray: &Ray,
    ) -> Vec<PickHit> {
        match self.raw(groups, first_patch, ray) {
            Err(HitTestError::Ambiguous { hits }) => hits,
            other => panic!("a tie between faces refuses: {other:?}"),
        }
    }

    /// The door's answer, whatever it is.
    fn raw(
        &self,
        groups: &[&[[Point3<f64>; 3]]],
        first_patch: &[usize],
        ray: &Ray,
    ) -> Result<Option<PickHit>, HitTestError> {
        self.drawn(groups, first_patch, &vec![None; groups.len()], ray)
    }

    /// [`Door::raw`] with each target drawn under its own map.
    fn drawn(
        &self,
        groups: &[&[[Point3<f64>; 3]]],
        first_patch: &[usize],
        maps: &[Option<RigidMotion<f64>>],
        ray: &Ray,
    ) -> Result<Option<PickHit>, HitTestError> {
        let meshes: Vec<Mesh> = groups
            .iter()
            .zip(first_patch)
            .map(|(g, &p)| mesh_over(&self.base, g, p))
            .collect();
        let picks: Vec<MeshPick> = meshes
            .iter()
            .map(|m| MeshPick::build(m).expect("the triangles index"))
            .collect();
        let targets: Vec<PickTarget<'_>> = picks
            .iter()
            .zip(maps)
            .map(|(p, &map)| PickTarget::new(&self.ev, self.node, 0, p).drawn(map))
            .collect();
        pick_face(&self.ev, &targets, ray)
    }

    /// Whether `point`, in the ray's coordinates, is in front along
    /// `ray` beside one target per group (`mark_in_front`).
    fn shows(
        &self,
        groups: &[&[[Point3<f64>; 3]]],
        first_patch: &[usize],
        ray: &Ray,
        point: Point3<f64>,
    ) -> bool {
        let meshes: Vec<Mesh> = groups
            .iter()
            .zip(first_patch)
            .map(|(g, &p)| mesh_over(&self.base, g, p))
            .collect();
        let picks: Vec<MeshPick> = meshes
            .iter()
            .map(|m| MeshPick::build(m).expect("the triangles index"))
            .collect();
        let targets: Vec<PickTarget<'_>> = picks
            .iter()
            .map(|p| PickTarget::new(&self.ev, self.node, 0, p))
            .collect();
        mark_in_front(&self.ev, &targets, ray, &Mark { on: None, point }).expect("no error")
    }
}

/// The names the refusal lists, in its own order.
fn named(hits: &[PickHit]) -> Vec<String> {
    hits.iter().map(|h| h.name.to_string()).collect()
}

fn band() -> Tolerance {
    Tol::witness().get()
}

/// `K·ε`, beyond which the band orders two points.
fn apart() -> f64 {
    band().k * band().eps
}

fn met(ray: &Ray, tri: &[Point3<f64>; 3], what: &str) -> f64 {
    ray_triangle(ray, tri).unwrap_or_else(|| panic!("{what} is crossed"))
}

/// A right triangle in the plane `z = z`, legs along `x` and `y` from
/// `(x, y)`.
fn flat(x: f64, y: f64, z: f64, leg: f64) -> [Point3<f64>; 3] {
    [
        Point3::new(x, y, z),
        Point3::new(x + leg, y, z),
        Point3::new(x, y + leg, z),
    ]
}

/// **Two faces are ordered beyond `K·ε` and tied within it**, whatever
/// order the targets are offered in: two parallel triangles of two
/// faces of the cube, crossed square on at a gap of half the band, none,
/// and twice the band.
#[test]
fn the_band_orders_two_faces_beyond_k_eps_and_ties_them_within() {
    let door = Door::new("pick_band_two_faces");
    let ray = down_from(0.25, 0.25, 2.0);
    let near = flat(0.0, 0.0, 1.0, 1.0);
    let names = [
        door.ask_from(&[&[near]], &[0], &ray).name.to_string(),
        door.ask_from(&[&[near]], &[1], &ray).name.to_string(),
    ];
    for (gap, tied) in [(0.5, true), (0.0, true), (2.0, false)] {
        let far = flat(0.0, 0.0, 1.0 - gap * apart(), 1.0);
        for (groups, patches) in [([near, far], [0, 1]), ([far, near], [1, 0])] {
            let answer = door.raw(&[&[groups[0]], &[groups[1]]], &patches, &ray);
            match answer {
                Err(HitTestError::Ambiguous { hits }) if tied => {
                    let mut got = named(&hits);
                    got.sort();
                    let mut want = names.to_vec();
                    want.sort();
                    assert_eq!(got, want, "both faces at a gap of {gap} K·ε");
                }
                Ok(Some(hit)) if !tied => {
                    assert_eq!(
                        hit.name.to_string(),
                        names[0],
                        "the nearer face at a gap of {gap} K·ε"
                    );
                    assert_eq!(hit.t, 1.0, "at its own crossing");
                }
                other => panic!("a gap of {gap} K·ε answered {other:?}"),
            }
        }
    }
}

/// **The box cull keeps a crossing the band ties with the least one,
/// far along the ray.** A wide face crossed at a slope of a
/// thousandth, and a small steep face past the crossing where the ray is
/// still within half a band of the wide face's plane — further along
/// than ten of the small face's own diameters. The band does not order
/// the two, so the door refuses with both; a cull that read only the
/// small triangle's own extent would skip it and answer the wide face.
#[test]
fn the_cull_keeps_a_crossing_the_band_ties_far_along_the_ray() {
    let door = Door::new("pick_band_far_tie");
    let wide = flat(-10.0, -10.0, 0.0, 20.0);
    let slope = 1e-3;
    let along = 0.5 * apart() / slope;
    let side = 0.05 * along;
    let ray = Ray {
        origin: Point3::new(1.0, 0.0, slope),
        dir: Vec3::new(-1.0, 0.0, -slope),
    };
    // Centred where the ray passes, half a band under the wide face.
    let low = -slope * along;
    let small = [
        Point3::new(-along, -side, low - side),
        Point3::new(-along, side, low - side),
        Point3::new(-along, 0.0, low + side),
    ];
    let t_wide = met(&ray, &wide, "the wide face");
    let t_small = met(&ray, &small, "the small face");
    assert!(
        t_small - t_wide > 8.0 * side,
        "the premise: the small face is further along than its own size ({t_wide}, {t_small})"
    );
    let hits = door.tied(&[&[wide], &[small]], &[0, 1], &ray);
    assert_eq!(hits.len(), 2, "both faces: {:?}", named(&hits));
}

/// **The same triangle under two faces refuses with both** — nothing is
/// left to choose with, and choosing anyway would be choosing which face
/// to NAME on a rule the user never asked for. The door names both, at
/// the one point they agree on, and swapping the targets swaps the
/// LIST's order and nothing else.
#[test]
fn the_same_triangle_under_two_faces_refuses_with_both() {
    let tri = [
        Point3::new(1.0, 1.0, 1.0),
        Point3::new(5.0, 1.0, 1.0),
        Point3::new(1.0, 5.0, 1.0),
    ];
    let ray = down_from(2.0, 2.0, 3.0);
    let t = met(&ray, &tri, "the interior hit");
    let door = Door::new("pick3_equal_widths");
    let one = door.ask_from(&[&[tri]], &[0], &ray);
    let two = door.ask_from(&[&[tri]], &[1], &ray);
    assert_ne!(
        one.name, two.name,
        "the fixture: the two targets carry the triangle under different faces"
    );
    let first = door.tied(&[&[tri], &[tri]], &[0, 1], &ray);
    let second = door.tied(&[&[tri], &[tri]], &[1, 0], &ray);
    assert_eq!(
        named(&first),
        vec![one.name.to_string(), two.name.to_string()],
        "both faces are refused, listed in target order"
    );
    assert_eq!(
        named(&second),
        vec![two.name.to_string(), one.name.to_string()],
        "and swapping the targets swaps the LIST and nothing else"
    );
    for hit in first.iter().chain(&second) {
        assert_eq!(hit.t, t, "every entry is the one crossing");
        assert_eq!(
            hit.point.to_array(),
            [2.0, 2.0, 1.0],
            "at the one point: the refusal names faces, not places"
        );
    }
}

/// **A ray down a shared edge refuses with BOTH faces.**
///
/// Two triangles mirrored across the segment from `(0, 0, 0)` to
/// `(1, 0, 0)`, carried under two different faces of the cube, and a
/// `−z` ray through the segment's midpoint: both are crossed at the
/// midpoint. The geometry names no face, so the door names none either,
/// and offering the targets the other way round reverses the list and
/// changes nothing else.
#[test]
fn a_ray_down_a_shared_edge_refuses_with_both_faces() {
    let shared = [Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)];
    let above = [shared[0], shared[1], Point3::new(0.5, 1.0, 0.0)];
    let below = [shared[0], shared[1], Point3::new(0.5, -1.0, 0.0)];
    let midpoint = Point3::new(0.5, 0.0, 0.0);
    let ray = down_from(midpoint.x, midpoint.y, 2.0);

    let door = Door::new("pick3_shared_edge_refuses");
    let hits = door.tied(&[&[above], &[below]], &[0, 1], &ray);
    assert_eq!(hits.len(), 2, "one hit per tied face: {:?}", named(&hits));
    for (i, hit) in hits.iter().enumerate() {
        assert_eq!(hit.t, 2.0, "tied face {i} answers the midpoint at t = 2");
        assert!(
            hit.point.same_bits(midpoint),
            "and places it at the shared edge's midpoint: every tied hit is TRUE"
        );
    }
    assert_ne!(
        hits[0].name, hits[1].name,
        "the two entries are two faces, not one face met twice"
    );

    let swapped = door.tied(&[&[below], &[above]], &[1, 0], &ray);
    assert_eq!(
        named(&swapped),
        named(&hits).into_iter().rev().collect::<Vec<_>>(),
        "offering the targets the other way round reverses the LIST"
    );
}

/// **Several triangles of ONE face are one answer, not a tie**, at the
/// least `t` among them.
///
/// A face split along a diagonal, both halves carried under the SAME
/// face of the cube, the second half chorded a few ulps further along
/// the ray — the seam a tessellation actually leaves — and a ray down
/// that diagonal: both halves are crossed, the band does not order them,
/// and they name one face, so the door answers it. The far half is
/// offered FIRST, so a door answering its first member rather than its
/// least reds.
#[test]
fn several_triangles_of_one_face_answer_that_face() {
    let sag = 2e-15;
    let corners = [
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 1.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
    ];
    let dropped = |p: Point3<f64>| Point3::new(p.x, p.y, p.z - sag);
    let halves = [
        [
            dropped(corners[0]),
            dropped(corners[1]),
            dropped(corners[2]),
        ],
        [corners[0], corners[2], corners[3]],
    ];
    let ray = down_from(0.5, 0.5, 3.0);
    let ts = [
        met(&ray, &halves[0], "the first half"),
        met(&ray, &halves[1], "the second half"),
    ];
    assert!(
        ts[1] < ts[0],
        "the premise: the halves answer different parameters, the second the least ({ts:?})"
    );

    let door = Door::new("pick3_one_face_diagonal");
    let hit = door.ask_from(&[&[halves[0]], &[halves[1]]], &[0, 0], &ray);
    let one = door.ask_from(&[&[halves[0]]], &[0], &ray);
    assert_eq!(
        hit.name, one.name,
        "the door answers that face rather than refusing"
    );
    assert_eq!(hit.t, ts[1], "at the least of the members' parameters");
}

/// **A target drawn back onto its twin ties with it.** One target is
/// drawn under a turned pose some six hundred lengths out and then
/// under that pose's inverse — so it is drawn on the other's own points
/// to within the composition's rounding — and the ray, carried into it
/// through the composed map, is the other's only to within that
/// rounding. The band does not order the two crossings, so the door
/// refuses with both faces.
#[test]
fn a_target_drawn_back_onto_its_twin_ties_with_it() {
    let door = Door::new("pick_band_drawn_twin");
    let tri = flat(0.0, 0.0, 0.5, 1.0);
    let ray = Ray {
        origin: Point3::new(0.1937163044692767, 0.2994268491213239, 2.6082205868004436),
        dir: Vec3::new(0.0109177547684072, 0.0136332019389465, -0.6497715990543889),
    };
    let away = Vec3::new(-423.0, 395.375, 177.0);
    let axis = Vec3::new(0.3, -0.5, 0.8);
    let turn = |angle: f64| Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    let pose = Affine3::translation(away) * turn(0.7);
    let back = turn(-0.7) * Affine3::translation(Vec3::new(-away.x, -away.y, -away.z));
    let composed = rigid(&(back * pose), Tol::witness());
    assert_ne!(
        composed.to_affine().components().map(f64::to_bits),
        Affine3::<f64>::identity().components().map(f64::to_bits),
        "the premise: the composed map is the identity only to within its rounding"
    );
    let groups: [&[[Point3<f64>; 3]]; 2] = [&[tri], &[tri]];
    let answer = door.drawn(&groups, &[0, 1], &[None, Some(composed)], &ray);
    match answer {
        Err(HitTestError::Ambiguous { hits }) => {
            assert_eq!(hits.len(), 2, "both faces: {:?}", named(&hits));
        }
        other => panic!("the twins are one place: {other:?}"),
    }
}

/// **The cull keeps a crossing half a band behind a tiny one.** Two
/// triangles a hundredth of a band across, of two faces, square on to
/// the ray half a band apart: the band does not order them, so the door
/// refuses with both. A cull that read their diameters without the band
/// would set the second aside and answer the first.
#[test]
fn the_cull_keeps_a_crossing_half_a_band_behind_a_tiny_one() {
    let door = Door::new("pick_band_tiny_pair");
    let leg = 0.01 * apart();
    let near = flat(0.25 - leg / 3.0, 0.25 - leg / 3.0, 1.0, leg);
    let far = flat(0.25 - leg / 3.0, 0.25 - leg / 3.0, 1.0 - 0.5 * apart(), leg);
    let ray = down_from(0.25, 0.25, 2.0);
    let hits = door.tied(&[&[near], &[far]], &[0, 1], &ray);
    assert_eq!(hits.len(), 2, "both faces: {:?}", named(&hits));
}

/// **A point on a face, off the ray, is not hidden by that face**, and a
/// point a millimetre behind it is. The face is tilted, so the ray
/// crosses it before it reaches the point's own parameter; what keeps
/// the point in front is that it lies on the face's triangle.
#[test]
fn a_point_on_a_face_off_the_ray_is_not_hidden_by_it() {
    let door = Door::new("pick_band_mark_on_face");
    // The plane z = 1 + x/2, over the origin.
    let tilted = [
        Point3::new(-1.0, -1.0, 0.5),
        Point3::new(1.0, -1.0, 1.5),
        Point3::new(0.0, 1.0, 1.0),
    ];
    let ray = down_from(0.0, 0.0, 2.0);
    let on = Point3::new(-0.001, 0.0, 1.0 - 0.0005);
    assert!(
        door.shows(&[&[tilted]], &[0], &ray, on),
        "the point lies on the face"
    );
    let behind = Point3::new(-0.001, 0.0, 1.0 - 0.0005 - 0.001);
    assert!(
        !door.shows(&[&[tilted]], &[0], &ray, behind),
        "a point behind the face is hidden"
    );
}

/// **A far eye reads a turned twin as its twin.** One target holds a
/// triangle as it stands; the other holds that triangle turned back by
/// a rotation and is drawn under the rotation, so the two are drawn on
/// one another to a rounding. The eye is 1e15 m back along the ray: the
/// ray is posed where it enters the session box before it is carried,
/// so the carry through the rotation rounds as an in-box one does and
/// the twins are met at one point. Carried from the eye, the rotation's
/// rounding of the eye's coordinates — a tenth of a metre — moves one
/// twin's ray off the other's by that much.
#[test]
fn a_far_eye_reads_a_drawn_twin_as_its_twin() {
    let door = Door::new("pick_band_far_eye_twin");
    let tri = flat(0.0, 0.0, 0.5, 1.0);
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, -0.5, 0.8), 0.7);
    let back = turn.inverse();
    let turned = tri.map(|p| back.transform_point(p));
    let dir = Vec3::new(0.0109177547684072, 0.0136332019389465, -0.6497715990543889);
    let on = Point3::new(0.1937163044692767, 0.2994268491213239, 0.5);
    let ray = Ray {
        origin: on - dir * 1.0e15,
        dir,
    };
    let groups: [&[[Point3<f64>; 3]]; 2] = [&[tri], &[turned]];
    match door.drawn(
        &groups,
        &[0, 1],
        &[None, Some(rigid(&turn, Tol::witness()))],
        &ray,
    ) {
        Err(HitTestError::Ambiguous { hits }) => {
            assert_eq!(hits.len(), 2, "both faces: {:?}", named(&hits));
            // One place: the two rays the twins are read on are the one
            // ray carried, so they cross the drawn triangle at one point.
            let apart = (hits[0].point - hits[1].point).norm();
            assert!(
                apart < 1e-9,
                "the twins are met {apart:e} m apart: {hits:?}"
            );
        }
        other => panic!("the twins are one place: {other:?}"),
    }
}

/// **A face seen at six degrees is picked, at every ε** — the run's
/// admission floor included, where a slope bound read off the rounding
/// reach would have called it a graze.
#[test]
fn a_face_seen_at_six_degrees_is_picked() {
    let door = Door::new("pick_band_six_degrees");
    let face = flat(-1.0, -1.0, 0.5, 4.0);
    let sine = 6.0_f64.to_radians().sin();
    let on = Point3::new(0.25, 0.25, 0.5);
    let dir = Vec3::new((1.0 - sine * sine).sqrt(), 0.0, -sine);
    let ray = Ray {
        origin: on - dir * 2.0,
        dir,
    };
    let hit = door.ask_from(&[&[face]], &[0], &ray);
    assert!((hit.t - 2.0).abs() < 1e-9, "met at its reach: {}", hit.t);
}

/// **Twins tie at every slope.** One target drawn under a turned pose
/// and its inverse, composed, the other as it stands, both the same
/// face-wide triangle, and rays down to a slope of 1e-11: the carry's
/// rounding slides the two crossings apart along the ray by that
/// rounding over the slope, inside their one plane, so each still lies
/// on the other's triangle and the door refuses with both.
#[test]
fn twins_tie_at_every_slope() {
    let door = Door::new("pick_band_shallow_twins");
    let tri = flat(-2.0, -2.0, 0.5, 6.0);
    let away = Vec3::new(-423.0, 395.375, 177.0);
    let axis = Vec3::new(0.3, -0.5, 0.8);
    let turn = |angle: f64| Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    let composed = turn(-0.7)
        * Affine3::translation(Vec3::new(-away.x, -away.y, -away.z))
        * Affine3::translation(away)
        * turn(0.7);
    let groups: [&[[Point3<f64>; 3]]; 2] = [&[tri], &[tri]];
    let on = Point3::new(0.3, 0.2, 0.5);
    for exponent in [-1, -3, -5, -7, -9, -11] {
        let sine = 10f64.powi(exponent);
        let dir = Vec3::new(
            0.6 * (1.0 - sine * sine).sqrt(),
            0.8 * (1.0 - sine * sine).sqrt(),
            -sine,
        );
        let ray = Ray {
            origin: on - dir * 0.5,
            dir,
        };
        match door.drawn(
            &groups,
            &[0, 1],
            &[None, Some(rigid(&composed, Tol::witness()))],
            &ray,
        ) {
            Err(HitTestError::Ambiguous { hits }) => {
                assert_eq!(
                    hits.len(),
                    2,
                    "both faces at sine {sine:e}: {:?}",
                    named(&hits)
                );
            }
            other => panic!("the twins are one place at sine {sine:e}: {other:?}"),
        }
    }
}

/// **The door's front is closed under unordered pairs, whatever order
/// the crossings arrive in.** Faces A and B are flat, half a band apart
/// down the ray; face C, tilted 30°, crosses the ray a further 0.7 band
/// down, so it is unordered with B and not with A. C's box is entered
/// first, A then becomes the least, and B arrives last: C joins the
/// front only through B, after the fact. A and B are one face and C
/// another, so the door refuses with both.
#[test]
fn the_door_front_joins_a_crossing_met_before_its_link() {
    let door = Door::new("pick_band_late_link");
    let step = 0.7 * apart();
    let a = flat(-0.5, -0.5, 1.0, 1.5);
    let b = flat(-0.5, -0.5, 1.0 - step, 1.5);
    let slope = 30.0_f64.to_radians().tan();
    let z = |x: f64, y: f64| (x, y, 1.0 - 2.0 * step + slope * (y - 0.25));
    let corner = |(x, y, z): (f64, f64, f64)| Point3::new(x, y, z);
    let c = [
        corner(z(-0.5, -0.5)),
        corner(z(1.0, -0.5)),
        corner(z(0.25, 1.0)),
    ];
    let ray = down_from(0.25, 0.25, 2.0);
    let hits = door.tied(&[&[a], &[b], &[c]], &[0, 0, 1], &ray);
    assert_eq!(hits.len(), 2, "both faces: {:?}", named(&hits));
}
