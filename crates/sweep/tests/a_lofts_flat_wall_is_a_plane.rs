//! **A loft's flat wall is stored as a plane** (DESIGN `[surfaces]`;
//! `crates/sweep/README.md`, "What kind a loft's wall is"): the loft
//! reads each wall's kind off the sections it joins, stores the plane a
//! margin decides, and keeps the net everywhere else.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{brick, finished, rigid_places, stacked_at, turn_about};
use sweep::{ExtrudeSide, Extrusion, LoftError, Lofted, OneWall, Section, extrude, loft_body};
use topo::{AtRestBody, Body, SplitPart};

fn tol() -> Tol {
    Tol::witness()
}

fn polygon(corners: &[(f64, f64)]) -> Section {
    vec![RawLoop::polygon(
        corners.iter().map(|&(x, y)| Point2::new(x, y)),
    )]
}

/// The square `[−r, r]²`, turned by `angle` about its centre.
fn turned_square(r: f64, angle: f64) -> Section {
    let (s, c) = angle.sin_cos();
    polygon(&[(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| (x * c - y * s, x * s + y * c)))
}

fn square(r: f64) -> Section {
    turned_square(r, 0.0)
}

/// The square `[−1, 1]²` whose `+x` side is an arc of bulge `b`, a line
/// at zero.
fn bulged(b: f64) -> Section {
    let p = Point2::new;
    vec![bulge_loop(vec![
        (p(-1.0, -1.0), 0.0),
        (p(1.0, -1.0), b),
        (p(1.0, 1.0), 0.0),
        (p(-1.0, 1.0), 0.0),
    ])]
}

fn loft(
    what: &str,
    sections: &[Section],
    places: &[SketchPlane<f64>],
    degree: usize,
) -> Lofted<f64> {
    loft_body::<f64>(sections, places, &sweep::LoftMatch::InOrder, degree, tol()).unwrap_or_else(
        |e| {
            panic!(
                "{what}: the loft builds: {}",
                e.render(geom_brep::recourse::Reading::Build)
            )
        },
    )
}

/// Faces on planes and faces on nets, and no face on anything else.
fn planes_and_nets(body: &Body<f64>) -> (usize, usize) {
    let (mut planes, mut nets) = (0, 0);
    for (f, _) in body.faces() {
        match body.face_surface(f).unwrap() {
            Surface::Plane { .. } => planes += 1,
            Surface::Nurbs(_) => nets += 1,
            other => panic!("a loft's face is a plane or a net, not {other:?}"),
        }
    }
    (planes, nets)
}

/// Edges on lines, circles and nets.
fn carriers(body: &Body<f64>) -> (usize, usize, usize) {
    let mut n = (0, 0, 0);
    for (e, _) in body.edges() {
        match body.stored_curve(e).unwrap().carrier() {
            Curve3::Line(_) => n.0 += 1,
            Curve3::Circle(..) => n.1 += 1,
            _ => n.2 += 1,
        }
    }
    n
}

fn counts(body: &Body<f64>) -> (usize, usize, usize) {
    (
        body.vertices().count(),
        body.edges().count(),
        body.faces().count(),
    )
}

fn volume(body: &AtRestBody<f64>) -> (f64, f64) {
    let m = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("the body measures");
    (m.enclosure.volume, m.enclosure.volume_pad)
}

fn meshed(body: &AtRestBody<f64>, delta: f64) -> (usize, f64) {
    let mesh = mesh::tessellate(body, delta, tol()).expect("the body meshes");
    mesh::validate::check_mesh(&mesh).expect("the mesh is closed");
    (
        mesh.patches.iter().map(|p| p.triangles.len()).sum(),
        mesh::validate::signed_volume(&mesh),
    )
}

fn at_rest(what: &str, body: &Body<f64>) {
    assert_eq!(
        topo::validate_geometric(body, tol()),
        Ok(()),
        "{what}: tier 3"
    );
}

/// The rigid poses the rows run in: as authored, tilted about an oblique
/// axis, and tilted a kilometre out.
fn poses() -> [(&'static str, Affine3<f64>); 3] {
    let tilt = turn_about([0.0, 0.0, 0.0], [1.0, 2.0, 3.0], 0.7);
    [
        ("as authored", Affine3::identity()),
        ("tilted", tilt),
        (
            "tilted, far out",
            Affine3::translation(Vec3::new(700.0, -600.0, 400.0)) * tilt,
        ),
    ]
}

/// Sections at heights `zs`, carried by `pose`.
fn stacked(pose: &Affine3<f64>, zs: &[f64]) -> Vec<SketchPlane<f64>> {
    let at: Vec<Affine3<f64>> = zs
        .iter()
        .map(|&z| *pose * Affine3::translation(Vec3::new(0.0, 0.0, z)))
        .collect();
    rigid_places(&at, tol())
}

/// **A box is one body however it is swept**: lofted through two or four
/// sections at every degree, in every pose and at three sizes, it has the
/// extruded box's planes, lines, cells, volume and mesh.
#[test]
fn a_lofted_box_is_the_extruded_box() {
    for (pose, m) in poses() {
        for size in [1e-2, 1.0, 1e2] {
            let half = size * 0.5;
            let places = stacked(&m, &[0.0, size]);
            let profile = Profile::new(places[0], square(half))
                .validate(tol())
                .expect("the square validates");
            let depth = Extrusion::Distance {
                side: ExtrudeSide::Along,
                depth: size,
                slide: None,
            };
            let extruded = extrude(&profile, depth, tol())
                .expect("the box extrudes")
                .body;
            for (zs, degree) in [
                (&[0.0, 1.0][..], 1),
                (&[0.0, 0.3, 0.6, 1.0], 1),
                (&[0.0, 0.3, 0.6, 1.0], 2),
                (&[0.0, 0.3, 0.6, 1.0], 3),
            ] {
                let what = format!(
                    "{pose}, size {size:e}, {} sections, degree {degree}",
                    zs.len()
                );
                let zs: Vec<f64> = zs.iter().map(|z| z * size).collect();
                let lofted = loft(
                    &what,
                    &vec![square(half); zs.len()],
                    &stacked(&m, &zs),
                    degree,
                );
                at_rest(&what, &lofted.body);
                assert_eq!(planes_and_nets(&lofted.body), (6, 0), "{what}: six planes");
                assert_eq!(carriers(&lofted.body), (12, 0, 0), "{what}: twelve lines");
                assert_eq!(counts(&lofted.body), counts(&extruded), "{what}: the cells");
                assert_eq!(lofted.one_wall_junctions, [], "{what}: no net");
                assert_eq!(
                    lofted.closing_merge.is_some(),
                    zs.len() > 2 && degree == 1,
                    "{what}: slabs of one plane are glued, and nothing else is"
                );
                for (e, _) in lofted.body.edges() {
                    assert!(
                        matches!(
                            lofted.body.stored_curve(e).unwrap().description(),
                            geom_brep::EdgeDescription::Intersection { .. }
                        ),
                        "{what}: {e:?} is where its two planes cross"
                    );
                }
                let cube = size * size * size;
                let (a, pad_a) = volume(&lofted.body);
                let (b, pad_b) = volume(&extruded);
                assert!(
                    (a - b).abs() <= pad_a + pad_b + 1e-9 * cube,
                    "{what}: volume {a} against {b}"
                );
                let delta = 1e-3 * size;
                let ((na, va), (nb, vb)) = (meshed(&lofted.body, delta), meshed(&extruded, delta));
                assert_eq!(na, nb, "{what}: triangles");
                assert!(
                    (va - vb).abs() <= 1e-9 * cube,
                    "{what}: mesh volume {va} against {vb}"
                );
            }
        }
    }
}

/// **The band chooses a form and refuses nothing.** One corner of the far
/// square stands off the `−y` wall's plane by so many band widths: the
/// wall is a plane where the offset is decided zero, and its net in the
/// band and past it. The body builds each way.
#[test]
fn a_walls_fourth_corner_decides_its_form() {
    let eps = tol().eps();
    for (pose, m) in poses() {
        for (widths, plane) in [
            (0.0, true),
            (0.5, true),
            (0.99, true),
            (1.01, false),
            (9.9, false),
            (10.1, false),
        ] {
            for out in [1.0, -1.0] {
                // A far pose's own rounding is a share of the tightest
                // band, so the widths beside its ends are asked nearer in.
                let near_an_end = widths > 0.5 && widths < 10.1;
                if pose == "tilted, far out" && near_an_end && eps < 1e-9 {
                    continue;
                }
                let what = format!("{pose}, {widths} widths, side {out}");
                let off = out * widths * eps;
                let far = polygon(&[(-1.0, -1.0), (1.0, -1.0 - off), (1.0, 1.0), (-1.0, 1.0)]);
                let lofted = loft(&what, &[square(1.0), far], &stacked(&m, &[0.0, 2.0]), 1);
                let wall = lofted.side_faces[0][0][0][0].unwrap();
                assert_eq!(
                    matches!(lofted.body.face_surface(wall), Ok(Surface::Plane { .. })),
                    plane,
                    "{what}: the wall's kind"
                );
                assert_eq!(
                    planes_and_nets(&lofted.body),
                    if plane { (6, 0) } else { (5, 1) },
                    "{what}: the other walls are planes"
                );
                at_rest(&what, &lofted.body);
                let (v, pad) = volume(&lofted.body);
                assert!(
                    (v - 8.0).abs() <= pad + 1e-9 + 20.0 * eps,
                    "{what}: volume {v}"
                );
            }
        }
    }
}

/// A twisted wall is no plane: each of the four keeps its net.
#[test]
fn a_twisted_wall_keeps_its_net() {
    for (pose, m) in poses() {
        for angle in [1e-3, 0.3, -0.8] {
            let what = format!("{pose}, turned {angle}");
            let sections = [square(1.0), turned_square(1.0, angle)];
            let lofted = loft(&what, &sections, &stacked(&m, &[0.0, 2.0]), 1);
            assert_eq!(planes_and_nets(&lofted.body), (2, 4), "{what}");
            assert_eq!(
                lofted.one_wall_junctions,
                [],
                "{what}: every seam is a shared row"
            );
            at_rest(&what, &lofted.body);
        }
    }
}

/// **Slabs that lean differently are planes that stay apart**, each a
/// frustum's; and at a higher degree the same sections bend the wall, so
/// it is its net.
#[test]
fn slabs_at_different_slopes_stay_apart() {
    let sections = [1.0, 0.6, 1.3, 0.8].map(square);
    for (pose, m) in poses() {
        let places = stacked(&m, &[0.0, 0.5, 1.2, 2.0]);
        let lofted = loft(pose, &sections, &places, 1);
        assert_eq!(planes_and_nets(&lofted.body), (14, 0), "{pose}");
        assert_eq!(carriers(&lofted.body), (28, 0, 0), "{pose}");
        assert!(lofted.closing_merge.is_none(), "{pose}: nothing to glue");
        at_rest(pose, &lofted.body);
        let bent = loft(pose, &sections, &places, 2);
        assert_eq!(planes_and_nets(&bent.body), (2, 4), "{pose}: degree 2");
        at_rest(pose, &bent.body);
    }
}

/// **A loft holds flat and curved walls together.** The plane's seam with
/// a net is the net's column, on the line it is, and is recorded as such;
/// where two flat slabs meet they are one plane beside two nets.
#[test]
fn flat_and_curved_walls_share_a_loft() {
    for (pose, m) in poses() {
        let two = loft(
            pose,
            &[bulged(0.4), bulged(0.4)],
            &stacked(&m, &[0.0, 2.0]),
            1,
        );
        assert_eq!(planes_and_nets(&two.body), (5, 1), "{pose}");
        assert_eq!(
            carriers(&two.body),
            (10, 2, 0),
            "{pose}: every seam is a line"
        );
        let why: Vec<OneWall> = two.one_wall_junctions.iter().map(|&(_, why)| why).collect();
        assert_eq!(why, [OneWall::BesidePlane; 2], "{pose}");
        at_rest(pose, &two.body);

        // The net under the plane: their rim is the net's last row.
        let sections = [bulged(0.4), bulged(0.0), bulged(0.0)];
        let under = loft(pose, &sections, &stacked(&m, &[0.0, 1.0, 2.0]), 1);
        assert_eq!(planes_and_nets(&under.body), (6, 1), "{pose}");

        // The side is flat, flat again, then swells: its two flat slabs are
        // one plane, whose far rim the swelling wall starts from.
        let sections = [bulged(0.0), bulged(0.0), bulged(0.4)];
        let three = loft(pose, &sections, &stacked(&m, &[0.0, 1.0, 2.0]), 1);
        assert_eq!(planes_and_nets(&three.body), (6, 1), "{pose}");
        let merged = three
            .closing_merge
            .as_ref()
            .expect("the flat slabs are glued");
        assert_eq!(
            merged.groups.len(),
            3,
            "{pose}: the three flat sides, slab on slab, and none of the fourth"
        );
        at_rest(pose, &three.body);
        if pose != "as authored" {
            continue;
        }
        let (v, pad) = volume(&three.body);
        let (_, mesh_volume) = meshed(&three.body, 1e-3);
        assert!(
            (mesh_volume - v).abs() < 1e-3 + pad,
            "{pose}: mesh {mesh_volume}, volume {v}"
        );
    }
}

/// **Every key a merged loft hands back is live**, and walls glued into
/// one face name it alike.
#[test]
fn a_merged_lofts_keys_are_its_bodys() {
    let zs = [0.0, 0.5, 1.2, 2.0];
    let lofted = loft("box", &vec![square(1.0); 4], &stacked_at(&zs), 1);
    let body = &lofted.body;
    for (j, subs) in lofted.side_faces[0].iter().enumerate() {
        let faces: Vec<_> = subs[0].iter().map(|f| f.unwrap()).collect();
        assert!(
            faces
                .iter()
                .all(|&f| f == faces[0] && body.get_face(f).is_some())
        );
        let seams: Vec<_> = lofted.seam_edges[0][j]
            .iter()
            .map(|e| e.own().unwrap().first())
            .collect();
        assert!(
            seams
                .iter()
                .all(|&e| e == seams[0] && body.get_edge(e).is_some())
        );
        let rims: Vec<_> = lofted.rim_edges[0][j][0]
            .iter()
            .map(|rim| rim.as_ref().map(topo::EdgeRun::first))
            .collect();
        let ends = &lofted.section_vertices[0][j][0];
        assert_eq!((rims.len(), ends.len()), (4, 4));
        assert_eq!(
            (rims[1], rims[2], ends[1], ends[2]),
            (None, None, None, None)
        );
        for b in [0, 3] {
            let cap = if b == 0 { lofted.bottom } else { lofted.top };
            let held = topo::edge_faces(body, rims[b].unwrap());
            assert!(
                held.contains(&cap) && held.contains(&faces[0]),
                "rim {b} of side {j}"
            );
            assert!(body.get_vertex(ends[b].unwrap()).is_some());
        }
    }
}

/// **A solid operation takes a loft's planes as an extrusion's**: a loft
/// of flat walls and one bulged wall, cut by a plane through both and
/// drilled along its axis, measures its closed form.
#[test]
fn a_loft_with_plane_walls_is_cut_and_drilled() {
    let t = tol();
    let sections = [bulged(0.4), bulged(0.4), bulged(0.4)];
    let whole = loft("bulged box", &sections, &stacked_at(&[0.0, 1.0, 2.0]), 1);
    assert_eq!(
        planes_and_nets(&whole.body).0,
        5,
        "three flat sides, glued, and two caps"
    );
    let (v, pad) = volume(&whole.body);
    let plane =
        topo::test_support::split_plane(Point3::new(0.0, 0.25, 0.0), Vec3::new(0.0, 1.0, 0.0), t);
    let boxed = loft(
        "box",
        &vec![square(1.0); 3],
        &stacked_at(&[0.0, 1.0, 2.0]),
        1,
    );
    let cut = topo::split(&boxed.body, &plane, t).expect("a plane cuts the lofted box");
    for (part, want) in [(cut.above, 3.0), (cut.below, 5.0)] {
        let SplitPart::Body(part) = part else {
            panic!("both sides hold material")
        };
        assert!((volume(&part).0 - want).abs() < 1e-9, "a side of the cut");
        assert_eq!(counts(&part), (8, 12, 6), "a side of the cut is a box");
    }

    let drill = finished(
        "the drill",
        sweep::test_support::cylinder_of_arcs_at(2, 0.3, Point2::new(-0.2, 0.0), -1.0, 4.0, t),
        t,
    );
    let hole = core::f64::consts::PI * 0.09 * 2.0;
    let corner = finished(
        "a corner",
        brick::<f64>((-2.0, 0.0), (-2.0, 0.0), (-1.0, 3.0), t),
        t,
    );
    for (tool, taken, what) in [(&drill, hole, "drilled"), (&corner, 2.0, "a corner off")] {
        let built =
            topo::subtract(&whole.body, tool, t).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let left = &built.body().expect("material is left").body;
        at_rest(what, left);
        let (got, p) = volume(left);
        assert!((got - (v - taken)).abs() <= pad + p + 1e-6, "{what}: {got}");
    }
}

/// **The merge leaves what an extrusion builds**: over an outline with a
/// vertex inside a side, an extrusion sweeps the side whole, and a loft of
/// several slabs builds each piece and glues them all to the same body.
#[test]
fn a_collinear_vertex_leaves_the_extrusions_faces() {
    let outline = || {
        polygon(&[
            (-1.0, -1.0),
            (0.25, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
        ])
    };
    let profile = Profile::new(SketchPlane::xy(), outline())
        .validate(tol())
        .expect("the outline validates");
    let depth = Extrusion::Distance {
        depth: 2.0,
        side: ExtrudeSide::Along,
        slide: None,
    };
    let extruded = extrude(&profile, depth, tol()).expect("the outline extrudes");
    let lofted = loft(
        "a collinear vertex",
        &vec![outline(); 3],
        &stacked_at(&[0.0, 1.0, 2.0]),
        1,
    );
    assert_eq!(planes_and_nets(&lofted.body), (6, 0));
    assert_eq!(counts(&lofted.body), counts(&extruded.body));
    at_rest("a collinear vertex", &lofted.body);
}

/// **An enclosure scalar reads the kinds `f64` does**, over the poses and
/// sizes a box or a frustum is lofted at from point values, through two to
/// four sections. A kilometre out only degree one is asked: past it the
/// lofts refuse at `Interval` in either form
/// (`work/sectarms/a-loft-far-from-the-origin-refuses-at-interval-past-degree-one.md`).
/// At the least ε a box a hundred metres wide, or one far out, can refuse:
/// its enclosures are as wide as ε.
#[test]
fn an_enclosure_reads_the_same_kinds() {
    use geom_core::Interval;
    use sweep::test_support::{lift_places, lift_sections, loft_body_construction};
    let mut apart = Vec::new();
    for (pose, m) in poses() {
        for size in [1e-2, 1.0, 1e2] {
            for taper in [1.0, 0.7] {
                for (count, degree) in [(2, 1), (3, 1), (3, 2), (4, 3)] {
                    if degree > 1 && pose == "tilted, far out" {
                        continue;
                    }
                    let share = |i: usize| i as f64 / (count - 1) as f64;
                    let sections: Vec<Section> = (0..count)
                        .map(|i| square(size * (1.0 + (taper - 1.0) * share(i))))
                        .collect();
                    let zs: Vec<f64> = (0..count).map(|i| size * share(i)).collect();
                    let places = stacked(&m, &zs);
                    let kinds = planes_and_nets(&loft(pose, &sections, &places, degree).body);
                    let sections = lift_sections::<Interval>(&sections);
                    let places = lift_places::<Interval>(&places, tol());
                    let held = match loft_body_construction(
                        &sections,
                        &places,
                        &sweep::LoftMatch::InOrder,
                        degree,
                        tol(),
                    ) {
                        Ok(held) => held,
                        Err(e) => {
                            assert!(tol().eps() < 1e-10, "{pose}, {size}: {e}");
                            continue;
                        }
                    };
                    let planes = held
                        .body
                        .faces()
                        .filter(|&(f, _)| {
                            matches!(held.body.face_surface(f), Ok(Surface::Plane { .. }))
                        })
                        .count();
                    if planes != kinds.0 {
                        apart.push((pose, size, taper, count, degree, planes, kinds));
                    }
                }
            }
        }
    }
    assert!(
        apart.is_empty(),
        "planes at Interval, then at f64: {apart:#?}"
    );
}

/// **Slab walls glue beside a net at every scalar.** Three squares whose
/// one corner stands further out in the middle one, at degree 1: the two
/// sides that meet there twist in each slab and stay nets, and each other
/// side's two slab walls are one plane, bounded by seams on those nets. A
/// dual has no spline lane to read such a seam's dihedral by, and an
/// enclosure no certificate that the plane and the net cross along it, so
/// there the seam keeps the description the loft gave it.
#[test]
fn slab_walls_glue_beside_a_net_at_every_scalar() {
    fn kinds<T: geom_core::Decide + topo::AtRestPolicy>() -> (usize, usize) {
        let sections = [1.0, 1.25, 1.0]
            .map(|far| polygon(&[(-1.0, -1.0), (1.0, -1.0), (far, far), (-1.0, 1.0)]));
        let lofted = sweep::test_support::loft_body_construction::<T>(
            &sweep::test_support::lift_sections::<T>(&sections),
            &sweep::test_support::lift_places::<T>(&stacked_at(&[0.0, 1.0, 2.0]), tol()),
            &sweep::LoftMatch::InOrder,
            1,
            tol(),
        )
        .unwrap_or_else(|e| panic!("{}: {e}", core::any::type_name::<T>()));
        let body = &lofted.body;
        let on = |plane: bool| {
            body.faces()
                .filter(|&(f, _)| {
                    matches!(body.face_surface(f), Ok(Surface::Plane { .. })) == plane
                })
                .count()
        };
        (on(true), on(false))
    }
    // Two caps and two sides; two nets in each slab.
    assert_eq!(kinds::<f64>(), (4, 4));
    assert_eq!(kinds::<geom_core::Dual64>(), (4, 4));
    assert_eq!(kinds::<geom_core::Interval>(), (4, 4));
}

/// The rounded square of half width `r` whose corners are quarter turns of
/// radius `r / 2`.
fn rounded(r: f64) -> Section {
    rounded_by([r, r], r / 2.0, 0.0)
}

/// A rectangle of half widths `w` and `d`, its corners rounded by arcs of
/// radius `radius` that run smoothly into its sides, moved up by `up`.
fn rounded_by([w, d]: [f64; 2], radius: f64, up: f64) -> Section {
    let p = |x, y| Point2::new(x, y + up);
    let t = (core::f64::consts::PI / 8.0).tan();
    let (h, k) = (w - radius, d - radius);
    vec![bulge_loop(vec![
        (p(-h, -d), 0.0),
        (p(h, -d), t),
        (p(w, -k), 0.0),
        (p(w, k), t),
        (p(h, d), 0.0),
        (p(-h, d), t),
        (p(-w, k), 0.0),
        (p(-w, -k), t),
    ])]
}

/// **Slab walls glue where they run smoothly into a curved one.** Rounded
/// squares that shrink evenly: each side's two slab walls are one plane,
/// tangent all along to the corners' nets, which stay two each. The body
/// finishes and measures as the frustum it is, and a dual stores the same
/// planes. (An enclosure holds no arc section: its weight is no point there.)
///
/// Red where the merge asks the tangency's rule of a spline, which has no
/// implicit form for it to read: the loft then refuses `MergeUndecided`.
#[test]
fn slab_walls_glue_where_they_run_smoothly_into_a_net() {
    let sections = [1.0, 0.75, 0.5].map(rounded);
    let lofted = loft("rounded", &sections, &stacked_at(&[0.0, 1.0, 2.0]), 1);
    // Two caps and four sides; a net for each corner in each slab.
    assert_eq!(planes_and_nets(&lofted.body), (6, 8));
    let body = finished("the rounded frustum", lofted.body, tol());
    let area = 4.0 - (4.0 - core::f64::consts::PI) * 0.25;
    let want = area * 2.0 * (1.0 + 0.5 + 0.25) / 3.0;
    let (got, pad) = volume(&body);
    assert!(
        (got - want).abs() <= pad + 1e-9,
        "{got} ± {pad}, not {want}"
    );
    let dual = sweep::test_support::loft_body_construction::<geom_core::Dual64>(
        &sweep::test_support::lift_sections(&sections),
        &sweep::test_support::lift_places(&stacked_at(&[0.0, 1.0, 2.0]), tol()),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .unwrap_or_else(|e| panic!("at a dual: {e}"));
    let planes = dual
        .body
        .faces()
        .filter(|&(f, _)| matches!(dual.body.face_surface(f), Ok(Surface::Plane { .. })));
    assert_eq!(planes.count(), 6, "at a dual");
}

/// **A rounded barrel glues the sides that stay in one plane and no
/// other.** Rounded rectangles of half width 1, 1.4 and 1, corner radius
/// 0.3, one apart at degree 1: widening every way, no side's two walls are
/// one plane; with one side of every section on `y = 0`, that side's are;
/// widening along `x` alone, both sides across `y` are. The corners' nets
/// crease at the middle section. Each is the body it is as nets, at the
/// volume of its slabs: an outline of half widths `(w, d)` has area
/// `4wd − (4 − π)·0.09`.
///
/// Red where a glued side's edge asks the tangency's rule of the net beside
/// it: the loft then refuses `MergeUndecided`.
#[test]
fn a_rounded_barrel_glues_the_sides_that_stay_in_one_plane() {
    let half = [1.0, 1.4, 1.0];
    type At = fn(f64) -> ([f64; 2], f64);
    let kinds: [(&str, At, usize); 3] = [
        ("every way", |r| ([r, r], 0.0), 10),
        ("on y = 0", |r| ([r, r], r), 9),
        ("one way", |r| ([r, 1.0], 0.0), 8),
    ];
    for (what, at, planes) in kinds {
        let sections = half.map(|r| {
            let (wide, up) = at(r);
            rounded_by(wide, 0.3, up)
        });
        let slab = |a: f64, b: f64| {
            let ([w0, d0], [w1, d1]) = (at(a).0, at(b).0);
            let mid = 0.25 * (w0 + w1) * (d0 + d1);
            4.0 * (w0 * d0 + 4.0 * mid + w1 * d1) / 6.0 - (4.0 - core::f64::consts::PI) * 0.09
        };
        let want = slab(1.0, 1.4) + slab(1.4, 1.0);
        let places = stacked_at(&[0.0, 1.0, 2.0]);
        let lofted = loft(what, &sections, &places, 1);
        assert_eq!(planes_and_nets(&lofted.body), (planes, 8), "{what}");
        let body = finished(what, lofted.body, tol());
        let (got, pad) = volume(&body);
        assert!(
            (got - want).abs() <= pad + 1e-9,
            "{what}: {got} ± {pad}, not {want}"
        );
    }
}

/// **A plane wall with spline edges is read by every reader.** Rectangles
/// of half width 1, 1.3 and 1 and one depth, lofted at degree 2: the two
/// sides across the depth are planes whose seams are parabolas, and the
/// other two are nets. The body validates, measures and meshes to its
/// closed form, and a plane that crosses the plane walls and no net cuts it
/// in half.
#[test]
fn a_plane_wall_with_spline_edges_is_read_by_every_reader() {
    let t = tol();
    let across = |w: f64| polygon(&[(-w, -1.0), (w, -1.0), (w, 1.0), (-w, 1.0)]);
    let sections = [across(1.0), across(1.3), across(1.0)];
    for (pose, m) in &poses()[..2] {
        let barrel = loft(pose, &sections, &stacked(m, &[0.0, 1.0, 2.0]), 2);
        assert_eq!(planes_and_nets(&barrel.body), (4, 2), "{pose}");
        assert_eq!(carriers(&barrel.body), (8, 0, 4), "{pose}: spline seams");
        at_rest(pose, &barrel.body);
        // Half width 1 + 0.3 (1 − (z − 1)²), over a depth of 2.
        let want = 9.6;
        let (v, pad) = volume(&barrel.body);
        assert!((v - want).abs() <= pad + 1e-9, "{pose}: {v} ± {pad}");
        let (_, in_mesh) = meshed(&barrel.body, 1e-3);
        assert!((in_mesh - want).abs() < 2e-2, "{pose}: meshed {in_mesh}");
        let plane = topo::test_support::split_plane(
            m.transform_point(Point3::new(0.0, 0.0, 1.0)),
            m.transform_vec(Vec3::new(1.0, 0.0, 0.0)),
            t,
        );
        let cut = topo::split(&barrel.body, &plane, t)
            .unwrap_or_else(|e| panic!("{pose}: cut through the plane walls: {e:?}"));
        for part in [cut.above, cut.below] {
            let SplitPart::Body(part) = part else {
                panic!("{pose}: both sides hold material")
            };
            at_rest(pose, &part);
            let (got, p) = volume(&part);
            assert!(
                (got - want / 2.0).abs() <= p + 1e-6,
                "{pose}: half the barrel: {got} ± {p}"
            );
        }
    }
}

/// **A wedge in the band refuses, naming the wall.** Two flat slabs, or two
/// flat sides, that turn by a few band widths at the reach of their faces
/// are neither one plane nor two; each is stored as a plane, and the
/// closing merge asks whether they are one, as an extrusion's finish does.
/// Either wall of the pair is named.
#[test]
fn two_plane_walls_a_sliver_apart_refuse_typed() {
    let bend = 3.0 * tol().eps();
    let leaned = polygon(&[
        (-1.0, -1.0 - bend),
        (1.0, -1.0 - bend),
        (1.0, 1.0),
        (-1.0, 1.0),
    ]);
    let slabs = loft_body::<f64>(
        &[square(1.0), leaned, square(1.0)],
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    );
    let slabs = slabs.expect_err("a turn of six widths is not decided");
    let names = |refused: &LoftError, pair: [(usize, usize); 2]| {
        assert!(
            matches!(
                refused,
                LoftError::MergeUndecided {
                    site: Some(sweep::MergeSite::Wall { loop_index: 0, segment, slab }),
                    refusal,
                } if pair.contains(&(*segment, *slab))
                    && matches!(**refusal, topo::MergeCoplanarError::Escalated { .. })
            ),
            "{refused:?}"
        );
    };
    names(&slabs, [(0, 0), (0, 1)]);
    // The section reads the two sides as one line, half a width apart at
    // their ends; twelve up, the same turn stands three widths.
    let bend = tol().eps() / 4.0;
    let five: ProfileLoop<f64> = RawLoop::polygon(
        [
            (-1.0, -1.0),
            (0.0, -1.0 - bend),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
        ]
        .map(|(x, y)| Point2::new(x, y)),
    );
    let sides = loft_body::<f64>(
        &[vec![five.clone()], vec![five]],
        &stacked_at(&[0.0, 12.0]),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    );
    let sides = sides.expect_err("a turn of three widths is not decided");
    names(&sides, [(0, 0), (1, 0)]);
    let said = sides.to_string();
    assert!(
        said.contains("of loop 0, does not join the flat faces beside it"),
        "the wall is named: {said}"
    );
}

/// **A run of slabs that each lie in their neighbour's plane, where no one
/// plane holds the run, refuses naming the wall** (DESIGN
/// `[verdicts.consumers]`: which link to leave unglued would be a guess).
/// Eight slabs of a side bowed by two band widths; on nets the loft builds.
#[test]
fn slabs_that_drift_out_of_one_plane_refuse_naming_the_wall() {
    let bow = 2.0 * tol().eps();
    let heights: Vec<f64> = (0..=8).map(|i| f64::from(i) * 0.5).collect();
    let sections: Vec<Section> = (0..=8)
        .map(|i| {
            let t = f64::from(i) / 4.0 - 1.0;
            let y = -1.0 - bow * (1.0 - t * t);
            polygon(&[(-1.0, y), (1.0, y), (1.0, 1.0), (-1.0, 1.0)])
        })
        .collect();
    let places = stacked_at(&heights);
    let order = sweep::LoftMatch::InOrder;
    let refused = loft_body::<f64>(&sections, &places, &order, 1, tol())
        .expect_err("no one plane holds the bowed side");
    assert!(
        matches!(
            refused,
            LoftError::MergeUndecided {
                site: Some(sweep::MergeSite::Wall {
                    loop_index: 0,
                    segment: 0,
                    ..
                }),
                ..
            }
        ),
        "{refused:?}"
    );
    let said = refused.to_string();
    assert!(
        said.contains("segment 0 of loop 0, does not join the flat faces beside it"),
        "the wall is named: {said}"
    );
    sweep::test_support::loft_body_on_nets::<f64>(&sections, &places, &order, 1, tol())
        .expect("the nets build");
}

/// **Slabs stacked by hand refuse as the loft's do**: the bowed side of
/// [`slabs_that_drift_out_of_one_plane_refuse_naming_the_wall`] as eight
/// extrusions, each united onto the ones below it.
#[test]
fn slabs_stacked_by_hand_drift_out_of_one_plane_too() {
    let t = tol();
    let bow = 2.0 * t.eps();
    let at = |i: u32| {
        let t = f64::from(i) / 4.0 - 1.0;
        (f64::from(i) * 0.5, -1.0 - bow * (1.0 - t * t))
    };
    // The sketch is the `yz` plane, and the extrusion runs along `x`.
    let sketch = turn_about([0.0; 3], [1.0, 1.0, 1.0], core::f64::consts::TAU / 3.0);
    let places = rigid_places(&[sketch], t);
    let slab = |i: u32| {
        let ((low, a), (high, b)) = (at(i), at(i + 1));
        let quad = polygon(&[(a, low), (1.0, low), (1.0, high), (b, high)]);
        let profile = Profile::new(places[0], quad)
            .validate(t)
            .expect("the slab's section validates");
        let along = Extrusion::Distance {
            depth: 2.0,
            side: ExtrudeSide::Along,
            slide: None,
        };
        extrude(&profile, along, t).expect("the slab extrudes").body
    };
    let stacked = (1..8).try_fold(slab(0), |below, i| {
        topo::union(&below, &slab(i), t)
            .map(|built| built.body().expect("a union holds material").body.clone())
    });
    // Each union's merge reads one new slab against the plane that holds the
    // ones below, so what refuses is that pair and not the whole run. Were
    // these to unite, the loft would refuse more than they do.
    let refused = stacked.expect_err("the stacked slabs refuse");
    assert!(
        matches!(
            &refused,
            topo::BooleanError::Merge(merge)
                if matches!(merge.error(), topo::MergeCoplanarError::Escalated { .. })
        ),
        "{refused:?}"
    );
}

/// The volume between square-cornered sections `2·[a, b]·f` at `zs`, `f`
/// falling by `taper` a metre, all `scale` times that size.
fn tapered(ab: [f64; 2], taper: f64, scale: f64, zs: &[f64]) -> (Vec<Section>, f64) {
    let f = |z: f64| scale * (1.0 - taper * z);
    let sections = zs.iter().map(|&z| {
        let [a, b] = ab.map(|r| r * f(z));
        polygon(&[(-a, -b), (a, -b), (a, b), (-a, b)])
    });
    let area = |z: f64| 4.0 * ab[0] * ab[1] * f(z) * f(z);
    let slabs = zs.windows(2).map(|w| {
        let middle = area(0.5 * (w[0] + w[1]));
        scale * (w[1] - w[0]) * (area(w[0]) + 4.0 * middle + area(w[1])) / 6.0
    });
    (sections.collect(), slabs.sum())
}

/// **A thin slab of an even taper is no face of its own**, wherever it lies
/// in the stack and however thin: its own plane is as good as its corners'
/// rounding over its height, so it is read by its corners against the
/// broadest wall it runs on from. Two slabs of one height are read either
/// way round, and a corner halfway along a side makes no face either.
#[test]
fn a_thin_slab_runs_on_in_the_plane_beside_it() {
    let turned = turn_about([0.0; 3], [0.3, -0.6, 1.0], 1.1);
    for (pose, m) in [("steady", Affine3::identity()), ("turned", turned)] {
        for scale in [1.0, 10.0, 100.0] {
            for thin in [1e-2, 1e-3, 1e-4] {
                // Nets of a slab this thin refuse too: its section edges
                // read off their own caps.
                if scale > 50.0 && thin < 1e-3 {
                    continue;
                }
                for zs in [
                    vec![0.0, thin, 1.0 + thin],
                    vec![0.0, 1.0, 1.0 + thin],
                    vec![0.0, 0.5, 0.5 + thin, 1.0 + thin],
                    vec![0.0, 0.5, 1.0, 1.0 + thin],
                    vec![0.0, thin, 2.0 * thin, 1.0],
                ] {
                    for (ab, taper) in [([0.83, 1.31], 0.17), ([1.27, 0.71], 0.29)] {
                        let what = format!("{pose}, {scale} m, {zs:?}, {taper}");
                        let (sections, want) = tapered(ab, taper, scale, &zs);
                        let up: Vec<f64> = zs.iter().map(|z| z * scale).collect();
                        let lofted = loft(&what, &sections, &stacked(&m, &up), 1);
                        assert_eq!(counts(&lofted.body), (8, 12, 6), "{what}");
                        let (got, pad) = volume(&finished(lofted.body.clone(), tol()));
                        let slack = pad + 20.0 * tol().eps() * scale * scale;
                        assert!((got - want).abs() <= slack, "{what}: {got} of {want}");
                    }
                }
            }
        }
    }
}

/// **A bend is read off the thin slab's corners too**: beside a slab a metre
/// tall, one of a centimetre whose section stands a hundredth of a
/// tolerance out of line runs on in its plane, as it does half a tolerance
/// out; three out is in the band, and refuses naming the wall; thirty out
/// is a face of its own.
#[test]
fn a_thin_slabs_bend_is_read_off_its_corners() {
    let eps = tol().eps();
    for (off, faces) in [
        (0.01, Some(6)),
        (0.5, Some(6)),
        (3.0, None),
        (30.0, Some(7)),
    ] {
        let out = off * eps;
        let last = polygon(&[
            (-1.0, -1.0 - out),
            (1.0, -1.0 - out),
            (1.0, 1.0),
            (-1.0, 1.0),
        ]);
        let sections = [square(1.0), square(1.0), last];
        let places = stacked(&Affine3::identity(), &[0.0, 1.0, 1.01]);
        let made = loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 1, tol());
        match (made, faces) {
            (Ok(lofted), Some(faces)) => {
                assert_eq!(counts(&lofted.body).2, faces, "{off} tolerances out");
                let (got, pad) = volume(&finished(lofted.body, tol()));
                assert!((got - 4.04).abs() <= pad + 1e3 * eps, "{off}: {got}");
            }
            (Err(LoftError::MergeUndecided { site: Some(_), .. }), None) => {}
            (made, _) => panic!("{off} tolerances out: {:?}", made.map(|l| counts(&l.body))),
        }
    }
}

/// **Nothing adds up along a run**: slabs that each step a third of a
/// tolerance on from the one below are one face for as long as each lies in
/// the broadest one's plane, and the slab past the band is not.
#[test]
fn a_run_is_read_against_one_plane_and_not_from_slab_to_slab() {
    let eps = tol().eps();
    // The broadest first, then thin slabs whose sections step out evenly.
    let steps = 60;
    let zs: Vec<f64> = (0..=steps)
        .map(|i| {
            if i == 0 {
                0.0
            } else {
                1.0 + 0.01 * f64::from(i - 1)
            }
        })
        .collect();
    let sections: Vec<Section> = (0..=steps)
        .map(|i| {
            let out = f64::from((i - 1).max(0)) / 3.0 * eps;
            polygon(&[
                (-1.0, -1.0 - out),
                (1.0, -1.0 - out),
                (1.0, 1.0),
                (-1.0, 1.0),
            ])
        })
        .collect();
    let places = stacked(&Affine3::identity(), &zs);
    let made = loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 1, tol());
    match made {
        // Twenty tolerances out in all: one face would hold them all.
        Ok(lofted) => assert!(counts(&lofted.body).2 > 6, "one plane {} off", steps / 3),
        Err(LoftError::MergeUndecided { .. }) => {}
        Err(e) => panic!("{e:?}"),
    }
}

/// **A side of one thin slab drawn as two lines is one face, as an
/// extrusion's is**: the plane that its halves share changes no face, only
/// whether the closing merge can read that they are one. A side drawn bent
/// is two faces in both.
#[test]
fn a_thin_walls_collinear_corner_makes_no_face() {
    let turned = turn_about([0.0; 3], [0.3, -0.6, 1.0], 1.1);
    for (bend, faces) in [(0.0, 6), (0.1, 7)] {
        let split = |r: f64| {
            polygon(&[
                (-r, -r),
                (0.13 * r, -r * (1.0 + bend)),
                (r, -r),
                (r, r),
                (-r, r),
            ])
        };
        for thin in [1e-2, 1e-3, 1e-4] {
            let what = format!("bent {bend}, {thin} thin");
            let sections = [split(1.0), split(1.0 - 0.3 * thin)];
            let lofted = loft(&what, &sections, &stacked(&turned, &[0.0, thin]), 1);
            let profile = Profile::new(SketchPlane::xy(), split(1.0))
                .validate(tol())
                .expect("the outline validates");
            let depth = Extrusion::Distance {
                depth: thin,
                side: ExtrudeSide::Along,
                slide: None,
            };
            let extruded = extrude(&profile, depth, tol()).expect("the outline extrudes");
            assert_eq!(counts(&lofted.body), counts(&extruded.body), "{what}");
            assert_eq!(counts(&lofted.body).2, faces, "{what}");
        }
    }
}

/// **A cap and a wall a sliver out of its plane**: a tenth of the tolerance
/// is the cap's face still, with a hole through the loft and without, and a
/// whole one, two at the cap's far side, refuses naming the cap or the wall.
#[test]
fn a_wall_nearly_flush_with_a_cap_glues_or_refuses() {
    let t = tol();
    let rectangle = |[x0, x1]: [f64; 2], r: f64| polygon(&[(x0, -r), (x1, -r), (x1, r), (x0, r)]);
    for holed in [false, true] {
        let mut section = rectangle([0.0, 2.0], 1.0);
        if holed {
            section.extend(rectangle([0.75, 1.25], 0.25));
        }
        for widths in [-1.0, -0.1, 0.1, 1.0] {
            // The far section's side a metre back in the near cap's plane,
            // `widths` tolerances off it.
            let far = Affine3::translation(Vec3::new(-1.0, 0.0, widths * t.eps()))
                * turn_about([0.0; 3], [0.0, 1.0, 0.0], -1.2);
            let places = rigid_places(&[Affine3::identity(), far], t);
            let what = format!("{widths} widths, holed {holed}");
            let sections = [section.clone(), section.clone()];
            let lofted = loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 1, t);
            if widths.abs() < 1.0 {
                let lofted = lofted.unwrap_or_else(|e| panic!("{what}: {e}"));
                let (v, e, f) = if holed { (14, 21, 9) } else { (6, 9, 5) };
                assert_eq!(counts(&lofted.body), (v, e, f), "{what}");
                assert_eq!(planes_and_nets(&lofted.body), (f, 0), "{what}");
                at_rest(&what, &lofted.body);
            } else {
                let refused =
                    lofted.expect_err("two tolerances are neither one plane nor a corner");
                assert!(
                    matches!(
                        refused,
                        LoftError::MergeUndecided { site: Some(_), .. }
                            | LoftError::SliverRim { section: 0, .. }
                    ),
                    "{what}: {refused:?}"
                );
                eprintln!("PROBE {what}: {refused:?}");
            }
        }
    }
}

/// **A wall in a cap's plane is one face with it**, at either end: the far
/// section is turned about a line of the near one's plane and moved along
/// it, so that the wall between lies in that plane. The other walls and
/// their volume are the closed form's: a prism over the quadrilateral that
/// the two sections and the flush side bound in `y = 0`.
#[test]
fn a_wall_flush_with_a_cap_is_one_face_with_it() {
    let rectangle = |flip: f64| {
        let mut corners = [(0.0, -1.0), (2.0, -1.0), (2.0, 1.0), (0.0, 1.0)];
        if flip < 0.0 {
            corners = corners.map(|(x, y)| (-x, y));
            corners.reverse();
        }
        polygon(&corners)
    };
    for (pose, m) in poses() {
        for (angle, gap) in [(0.5_f64, 0.3), (1.2, 1.0)] {
            let far = Affine3::translation(Vec3::new(-gap, 0.0, 0.0))
                * turn_about([0.0; 3], [0.0, 1.0, 0.0], -angle);
            // The far cap flush instead: the same body from its other end,
            // the sketches turned over.
            let over = turn_about([0.0; 3], [0.0, 1.0, 0.0], core::f64::consts::PI);
            for (end, at, flip) in [
                ("the first cap", [m, m * far], 1.0),
                ("the last cap", [m * far * over, m * over], -1.0),
            ] {
                let what = format!("{pose}, {end}, turned {angle}");
                let sections = [rectangle(flip), rectangle(flip)];
                let lofted = loft(&what, &sections, &rigid_places(&at, tol()), 1);
                assert_eq!(planes_and_nets(&lofted.body), (5, 0), "{what}");
                assert_eq!(counts(&lofted.body), (6, 9, 5), "{what}");
                let cap = if flip > 0.0 {
                    lofted.bottom
                } else {
                    lofted.top
                };
                let walls = &lofted.side_faces[0];
                assert!(
                    walls.iter().any(|wall| wall[0][0] == Some(cap)),
                    "{what}: the flush wall is the cap's face"
                );
                at_rest(&what, &lofted.body);
                // The corners (0, 0), (2, 0), the far side's end and
                // (−gap, 0): a triangle of base 2 + gap under that end.
                let area = 0.5 * (2.0 + gap) * 2.0 * angle.sin();
                let (v, pad) = volume(&lofted.body);
                assert!(
                    (v - 2.0 * area).abs() <= pad + 1e-9 + 20.0 * tol().eps(),
                    "{what}: volume {v} against {}",
                    2.0 * area
                );
            }
        }
    }
}

/// **A seam that turns beside a merged plane builds at any size over ε**:
/// near a turn its faces cross at almost no angle, which no certificate
/// shows, and the edge keeps the net's column. Four slabs' width of a side
/// that stays, the sides beside it sliding, ten thousand ε across and a
/// hundred metres.
#[test]
fn a_turning_seam_beside_a_merged_plane_builds_when_small() {
    for scale in [1e4 * tol().eps(), 100.0] {
        turning_seams_beside_a_merged_plane(scale);
    }
}

/// [`a_turning_seam_beside_a_merged_plane_builds_when_small`] at one size.
fn turning_seams_beside_a_merged_plane(scale: f64) {
    let shape = |s: f64, r: f64| {
        polygon(
            &[
                (-1.0, -1.0),
                (0.3, -1.0),
                (1.5, -1.0 + s),
                (1.5, 2.0),
                (-2.5, 2.0),
                (-2.5, -1.0 + r),
            ]
            .map(|(x, y)| (x * scale, y * scale)),
        )
    };
    let runs = [
        [(0.0, 0.4), (-0.2, 0.4), (0.3, 0.4), (-0.495, 0.4)],
        [(-0.4, 0.6), (0.04, 0.0), (0.0, -0.2), (-0.16, 0.0)],
        [(0.6, -0.5), (0.53, -0.2), (0.05, 0.0), (-0.24, 0.0)],
    ];
    for (which, run) in runs.into_iter().enumerate() {
        let what = format!("run {which} at {scale:e}");
        let sections = run.map(|(s, r)| shape(s, r));
        let places = stacked_at(&[0.0, 1.0, 2.0, 3.0].map(|z| z * scale));
        let lofted = loft(&what, &sections, &places, 1);
        assert!(lofted.closing_merge.is_some(), "{what}: the side is glued");
        at_rest(&what, &lofted.body);
        let nets = sweep::test_support::loft_body_on_nets::<f64>(
            &sections,
            &places,
            &sweep::LoftMatch::InOrder,
            1,
            tol(),
        )
        .expect("the nets build");
        let ((a, pad_a), (b, pad_b)) = (volume(&lofted.body), volume(&nets.body));
        assert!(
            (a - b).abs() <= pad_a + pad_b + 1e-9 * scale.powi(3),
            "{what}: volume {a:e} against the nets' {b:e}"
        );
    }
}

/// **A wall from a line to a corner is a triangle, stored as its plane**,
/// and one from an arc to a corner keeps its net, which is a cone's: a
/// rectangle under a circle, and three triangles each turned half round on
/// the last, whose walls come to corners on both sides of the section
/// between them.
#[test]
fn a_wall_that_comes_to_a_corner_is_its_triangle() {
    use sweep::test_support::{rectangle_to_circle, vertex_struts};
    let (sections, places, struts) = rectangle_to_circle(4.0, 6.0);
    let hull = loft_body::<f64>(&sections, &places, &struts, 1, tol()).expect("the hull builds");
    assert_eq!(planes_and_nets(&hull.body), (2 + 4, 4));

    let triangle = |s: f64| polygon(&[(s, 0.0), (-0.5 * s, s), (-0.5 * s, -s)]);
    let (alternate, turned): (&[usize], &[usize]) = (&[0, 1, 1, 2, 2, 3], &[2, 2, 3, 3, 4, 4]);
    let stack = loft_body::<f64>(
        &[triangle(2.0), triangle(-2.0), triangle(2.0)],
        &stacked_at(&[0.0, 2.0, 4.0]),
        &vertex_struts(&[&[(3, alternate), (3, turned), (3, alternate)]]),
        1,
        tol(),
    )
    .expect("the two slabs build");
    assert_eq!(planes_and_nets(&stack.body), (2 + 12, 0));
    // Each slab is the prismatoid on its two triangles, by Simpson over the
    // area, whose middle section is a hexagon: the mean of the triangles'
    // areas and their mixed one.
    let area = |p: [(f64, f64); 3], q: [(f64, f64); 3]| {
        (0..3)
            .map(|i| {
                let ((ax, ay), (bx, by)) = (p[i], p[(i + 1) % 3]);
                // The support of `q` along the side's outward normal.
                let (nx, ny) = (by - ay, ax - bx);
                0.5 * q
                    .map(|(x, y)| x * nx + y * ny)
                    .into_iter()
                    .fold(f64::MIN, f64::max)
            })
            .sum::<f64>()
    };
    let corners = |s: f64| [(s, 0.0), (-0.5 * s, s), (-0.5 * s, -s)];
    let (p, q) = (corners(2.0), corners(-2.0));
    let want = 2.0 * 2.0 / 3.0 * (area(p, p) + area(p, q) + area(q, q));
    let (got, pad) = volume(&finished("the stack", stack.body.into_body(), tol()));
    assert!(
        (got - want).abs() <= pad + 1e-9 * want,
        "{got} ± {pad} against {want}"
    );
}
