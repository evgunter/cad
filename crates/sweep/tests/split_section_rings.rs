//! **A plane split through a holed body hands back halves that pass
//! the at-rest gate, with each holed section ONE face whose rings are
//! the holes' sections.** Every fixture is built through the public
//! doors (`topo::subtract`, `topo::union`, the sweep fixtures) and cut
//! by `split`.
//!
//! Two layers of the split meet here. The finish nests each section
//! polygon that is a hole into the section face around it, so a bored
//! body's section is an annulus rather than a face over the whole
//! outline plus a coplanar disc cancelling it. The join pairs a planar
//! face's crossings along that face's own line, so a ringed cap the
//! plane crosses is chorded beside its hole, not across it — and two
//! crossings on different faces, however close, never refuse. It pairs
//! a curved face's crossings along the face's section conic, so a steep
//! cut chords each wall face along the arc that lies in it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::bores::{
    bored_brick, halves_at_rest, section_faces, tilted, turned_cylinder, u_cut,
};
use crate::common::cavity::{brick, cut, prism, rod};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{bored_cylinder, finished};
use topo::splitting::{SplitError, SplitPlane, split};
use topo::validate::{validate_closed, validate_geometric};
use topo::{Body, mass_properties};

fn tol() -> Tol {
    Tol::witness()
}

fn at_x(x: f64) -> SplitPlane<f64> {
    topo::test_support::split_plane(
        Point3::new(x, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        geom_core::Tol::witness(),
    )
}

/// Each section face of `half` as `(sense, ring count)`, in face order.
fn sections(half: &Body<f64>, plane: &SplitPlane<f64>) -> Vec<(bool, usize)> {
    section_faces(half, plane)
        .iter()
        .map(|&f| {
            let face = half.get_face(f).unwrap();
            (face.sense.same_sense(), face.rings.len())
        })
        .collect()
}

/// Every face's ring count, summed.
fn rings(half: &Body<f64>) -> usize {
    half.faces().map(|(_, f)| f.rings.len()).sum()
}

fn volume(half: &(impl topo::test_support::Finishing<Scalar = f64> + Clone)) -> f64 {
    topo::test_support::pinned_volume(
        "the measured body",
        &topo::test_support::finished("the measured body", half.clone(), tol()),
        tol(),
    )
    .volume
}

/// **A bore the plane crosses all round is a ring of the one section
/// face**, on each half, for a centred rod, an off-centre one and the
/// bored cylinder, flat and tilted (the tilted bore's section is an
/// ellipse, nested by the carrier separation). Where the plane is flat
/// the halves' volumes are the closed forms: half the brick less half
/// the rod, half the annular cylinder.
#[test]
fn a_split_through_a_bore_makes_one_annular_section_face_per_half() {
    use core::f64::consts::PI;
    let cases = [
        (
            "cavity cut flat",
            bored_brick(0.0, 0.0, 1.0),
            tilted(1.25, 0.0, false),
            Some(20.0 - 1.25 * PI),
        ),
        (
            "cavity cut at tilt 0.3",
            bored_brick(0.0, 0.0, 1.0),
            tilted(1.25, 0.3, false),
            None,
        ),
        (
            "off-centre cavity cut flat",
            bored_brick(0.8, 0.0, 1.0),
            tilted(1.25, 0.0, false),
            Some(20.0 - 1.25 * PI),
        ),
        (
            "bored cylinder cut flat",
            bored_cylinder(0.3, 0.2, 0.37, tol()),
            tilted(0.5, 0.0, false),
            Some(0.5 * PI * (1.0 - 0.09)),
        ),
        (
            "bored cylinder cut at tilt 0.3",
            bored_cylinder(0.3, 0.2, 0.37, tol()),
            tilted(0.5, 0.3, false),
            None,
        ),
    ];
    for (what, body, plane, half_volume) in cases {
        for (side, half) in ["below", "above"]
            .into_iter()
            .zip(halves_at_rest(what, &body, &plane))
        {
            assert_eq!(
                sections(&half, &plane),
                vec![(true, 1)],
                "{what} {side}: one section face, the bore its one ring"
            );
            if let Some(v) = half_volume {
                assert!(
                    (volume(&half) - v).abs() < 1e-9,
                    "{what} {side}: volume {} against {v}",
                    volume(&half)
                );
            }
        }
    }
}

/// **The U-cutter's pockets are two rings of one section face.** The
/// plane at `x = 3` (and at `x = 3.9`) crosses both prongs, so each
/// half's section is the block's square with the prongs' two
/// rectangles as rings; the volumes are the block's slab less the
/// prongs' part of it (`x ∈ [2, 4]` of each, `0.5 × 2` in section).
#[test]
fn a_split_through_the_u_cutters_pockets_makes_one_face_with_two_rings() {
    let body = u_cut();
    for (x, below, above) in [(3.0, 46.0, 14.0), (3.9, 58.6, 1.4)] {
        let what = format!("U-cutter split at x = {x}");
        let plane = at_x(x);
        for ((side, half), v) in ["below", "above"]
            .into_iter()
            .zip(halves_at_rest(&what, &body, &plane))
            .zip([below, above])
        {
            assert_eq!(
                sections(&half, &plane),
                vec![(true, 2)],
                "{what} {side}: one section face, each prong a ring"
            );
            assert!(
                (volume(&half) - v).abs() < 1e-9,
                "{what} {side}: volume {} against {v}",
                volume(&half)
            );
        }
    }
}

/// **A ringed cap the plane crosses is chorded beside its hole.** A
/// steep plane meets the `z = 0` cap of the brick (`z = 1` of the
/// bored cylinder) through the bore's rim, and the other cap beside
/// it: the crossed cap's fragments are each one loop with no ring,
/// the other cap keeps its ring whole on the side the rim lies on, and
/// each half's section is one face notched by the bore. Two more rod
/// positions put the plane through the bore on both caps, so the bore
/// parts each half's section in two.
#[test]
fn a_split_through_a_ringed_cap_chords_it_beside_its_hole() {
    let cases = [
        (
            "off-centre cavity cut at tilt 1.4, flipped",
            bored_brick(0.8, 0.0, 1.0),
            tilted(1.25, 1.4, true),
            [vec![(true, 0)], vec![(true, 0)]],
            [1, 0],
        ),
        (
            "bored cylinder cut at tilt -1, flipped",
            bored_cylinder(0.3, 0.2, 0.37, tol()),
            tilted(0.5, -1.0, true),
            [vec![(true, 0)], vec![(true, 0)]],
            [0, 1],
        ),
        (
            "cavity about (0.4, -0.3) cut at tilt 1.4, flipped",
            bored_brick(0.4, -0.3, 1.0),
            tilted(1.25, 1.4, true),
            [vec![(true, 0), (true, 0)], vec![(true, 0), (true, 0)]],
            [0, 0],
        ),
        (
            "cavity about (0.5, 0) cut at tilt 1.4, flipped",
            bored_brick(0.5, 0.0, 1.0),
            tilted(1.25, 1.4, true),
            [vec![(true, 0), (true, 0)], vec![(true, 0), (true, 0)]],
            [0, 0],
        ),
    ];
    for (what, body, plane, section, ringed) in cases {
        for (((side, half), section), ringed) in ["below", "above"]
            .into_iter()
            .zip(halves_at_rest(what, &body, &plane))
            .zip(section)
            .zip(ringed)
        {
            assert_eq!(
                sections(&half, &plane),
                section,
                "{what} {side}: the section faces"
            );
            assert_eq!(
                rings(&half),
                ringed,
                "{what} {side}: the rings any face carries"
            );
        }
    }
}

/// **A bored brick splits validly at every tilt and rod offset, every
/// section face counter-clockwise, and the halves' volumes add to the
/// whole.** The steep rows refused (`RingHomingAmbiguous`,
/// `TornComponent`) or came back invalid (`LoopRoleInverted`) on main
/// before the join paired a planar face's crossings along its line.
/// (Review R2's grid.)
#[test]
fn a_bored_brick_splits_at_every_tilt_and_offset() {
    let whole = 40.0 - 2.5 * core::f64::consts::PI;
    // The volumes' agreement is read at the run's resolution.
    let close = (1e3 * tol().eps()).max(1e-6);
    let mut measured = 0;
    for (cx, cy) in [(0.0, 0.0), (0.4, -0.3), (0.5, 0.0), (0.95, 0.0)] {
        let body = bored_brick(cx, cy, 1.0);
        for t in [0.3, 0.9, 1.1, 1.4, 1.45] {
            for flip in [false, true] {
                let what = format!("rod ({cx}, {cy}) at tilt {t}, flipped {flip}");
                let plane = tilted(1.25, t, flip);
                let [below, above] = halves_at_rest(&what, &body, &plane);
                let [b, a] = [&below, &above].map(|h| {
                    topo::mass_properties(
                        &topo::test_support::finished(
                            "the measured body",
                            topo::Body::clone(h),
                            tol(),
                        ),
                        tol(),
                        topo::test_support::pinned_resolution(tol()),
                    )
                    .unwrap_or_else(|e| panic!("{what}: volume refused: {e:?}"))
                });
                let sum = b.enclosure.volume + a.enclosure.volume;
                assert!((sum - whole).abs() < close, "{what}: {sum} against {whole}");
                measured += 1;
                for (side, half) in [("below", &below), ("above", &above)] {
                    let s = sections(half, &plane);
                    assert!(
                        s.iter().all(|&(sense, _)| sense),
                        "{what} {side}: every section face counter-clockwise: {s:?}"
                    );
                }
            }
        }
    }
    assert_eq!(measured, 40, "every pose's volume is read");
}

/// **A hole inside an island inside a hole goes to the island.** The
/// block less an annular groove (`R ∈ [1, 2]`, from `z = 1` up) whose
/// island is bored at `R = 0.5`: on a plane through the groove each
/// half's section is two faces, the block's square holed by the groove
/// and the island's disc holed by the bore. (Review R2's row; R1's
/// nested tube is the same claim.)
#[test]
fn a_hole_in_an_island_in_a_hole_goes_to_the_island() {
    let block = brick(Point3::new(-3.0, -3.0, 0.0), Point3::new(3.0, 3.0, 4.0));
    let grooved = finished(
        "the grooved block",
        cut("groove", &block, &rod(Point2::new(0.0, 0.0), 2.0, 1.0, 5.0)),
        tol(),
    );
    let island = finished(
        "the island",
        rod(Point2::new(0.0, 0.0), 1.0, 0.5, 4.5),
        tol(),
    );
    let islanded = match topo::union(&grooved, &island, tol()) {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("the island unites: {:?}", other.err()),
    };
    let body = cut(
        "bore",
        &islanded,
        &rod(Point2::new(0.0, 0.0), 0.5, -1.0, 5.0),
    );
    for (t, flip) in [(0.0, false), (0.2, false), (0.4, true)] {
        let what = format!("plane through z = 2 at tilt {t}, flipped {flip}");
        let plane = tilted(2.0, t, flip);
        for (side, half) in ["below", "above"]
            .into_iter()
            .zip(halves_at_rest(&what, &body, &plane))
        {
            assert_eq!(
                sections(&half, &plane),
                vec![(true, 1), (true, 1)],
                "{what} {side}: the square holed by the groove, the island holed by the bore"
            );
        }
    }
}

/// **Two crossings on different faces never refuse, however close in
/// the sweep's order.** Two rods two apart in `y`, their facing seams
/// `g` apart in `x` with `g ∈ {2, 5, 9}·ε`, across the band's ambiguity
/// window `(ε, K·ε)` at every ε row; the cut is flat, so the sweep's
/// `u` is `x` exactly. No face holds crossings of both rods, so nothing
/// the join pairs depends on their order. (Review R1/R2, finding M1.)
#[test]
fn a_flat_cut_answers_whatever_the_gap_between_crossings_on_different_faces() {
    let block = brick(Point3::new(-2.5, -2.5, 0.0), Point3::new(2.5, 2.5, 2.5));
    let first = cut(
        "first rod",
        &block,
        &rod(Point2::new(0.5, 1.0), 0.5, -0.5, 3.5),
    );
    for g in [2.0, 5.0, 9.0].map(|k| k * tol().eps()) {
        let body = cut(
            "second rod",
            &first,
            &rod(Point2::new(1.5 + g, -1.0), 0.5, -0.5, 3.5),
        );
        let what = format!("seams {g:e} apart");
        let plane = tilted(1.25, 0.0, false);
        for (side, half) in ["below", "above"]
            .into_iter()
            .zip(halves_at_rest(&what, &body, &plane))
        {
            assert_eq!(sections(&half, &plane), vec![(true, 2)], "{what} {side}");
        }
    }
}

/// **A hairline slot crossed nearly along its length answers.** The
/// slot is `0.1 mm` wide (`w`) and the steep plane (tilt `t = 1.4`)
/// leans `±δ` off its axis, so on the `z = 0` cap the plane's line
/// crosses the slot's two long walls a real `w / δ` apart along the
/// line, while in the sweep's frame (`u` the plane's projection of
/// `x`) the two crossings differ in `u` by `δ·w·|cos²t − sin²t| /
/// (sin t·cos t)`. `δ` is chosen to put that at `5·ε`, inside the
/// band's ambiguity window `(ε, K·ε)` at every ε row: a pairing read
/// off the sweep's order with the band would refuse here. (Review R2,
/// finding M1.)
#[test]
fn a_hairline_slot_cut_nearly_along_its_axis_answers() {
    let t: f64 = 1.4;
    let w = 1e-4;
    let (s, c) = t.sin_cos();
    let lean = 5.0 * tol().eps() * s * c / (w * (c * c - s * s).abs());
    let block = brick(Point3::new(-3.0, -3.0, 0.0), Point3::new(3.0, 3.0, 2.5));
    let outline = [
        (-0.8, -w / 2.0),
        (1.2, -w / 2.0),
        (1.2, w / 2.0),
        (-0.8, w / 2.0),
    ]
    .map(|(x, y)| Point2::new(x, y));
    let body = cut("slot", &block, &prism(&outline, -0.5, 3.0));
    for delta in [lean, -lean] {
        let plane = topo::test_support::split_plane(
            Point3::new(0.0, 0.0, 1.25),
            Vec3::new(-s, -delta, -c).normalize(),
            geom_core::Tol::witness(),
        );
        halves_at_rest(&format!("off-axis by {delta:e}"), &body, &plane);
    }
}

/// **A cap line a hair off the sweep's `v` axis never refuses at the
/// join.** The brick with a rod of radius `0.25` at `(x0, 1.72)`, `x0`
/// the steep plane's trace on the `z = 0` cap, so the cap's four
/// crossings sit at `y = −2, 1.47, 1.97, 2` (gaps 3.47, 0.5, 0.03), and
/// the body turned `δ` about `x` so the cap line leans off `v` by about
/// `δ / sin t`. The leans `δ / sin t ∈ {±26, ±30}·ε` put the 0.03 gap's
/// `u` difference under `ε` and the 0.5 gap's over `K·ε` at every ε
/// row — a column order would read one line as two columns. Each face's crossings are ordered along that face's own
/// line, where these gaps are their real lengths, so no lean puts one
/// gap under the band and another over it: no lean refuses at the
/// join, the unleaned pose answers, and every pose that answers is at
/// rest. A lean that puts a crossing vertex's sector bisector in the
/// band refuses at the reduction (the divider's side, `topo::bound_side`), and one the
/// pcurve mint cannot certify refuses there — stages before and after
/// the join's order, not this row's subject.
/// (Review R1's concern.)
#[test]
fn a_cap_line_a_hair_off_the_sweeps_v_axis_never_refuses_at_the_join() {
    let t: f64 = 1.4;
    let x0 = 1.25 * t.cos() / t.sin();
    let body = bored_brick(x0, 1.72, 0.25);
    let eps = tol().eps();
    for d in [0.0, 26.0, -26.0, 30.0, -30.0].map(|k| k * eps * t.sin()) {
        let map = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), d);
        let posed =
            topo::transform_rigid(&body, &geom_core::test_support::rigid(&map, tol())).unwrap();
        let posed = sweep::test_support::finished("the posed", posed, tol());
        for flip in [true, false] {
            let what = format!("lean {d:e}, flipped {flip}");
            let plane = tilted(1.25, t, flip);
            match split(&posed, &plane, tol()) {
                Err(e @ SplitError::Join(_)) => panic!("{what}: refused at the join: {e:?}"),
                Err(e) if d == 0.0 => panic!("{what}: the unleaned pose refused: {e:?}"),
                Err(_) => continue,
                Ok(_) => {}
            }
            for (side, half) in ["below", "above"]
                .into_iter()
                .zip(halves_at_rest(&what, &posed, &plane))
            {
                assert!(
                    sections(&half, &plane).iter().all(|&(sense, _)| sense),
                    "{what} {side}: every section face counter-clockwise"
                );
            }
        }
    }
}

/// The vertex count of a face's outer loop.
fn outline_len(half: &Body<f64>, face: topo::FaceKey) -> usize {
    let outer = half.get_face(face).unwrap().outer;
    let topo::LoopBoundary::Cycle { first } = half.get_loop(outer).unwrap().boundary else {
        panic!("a section outline is a cycle");
    };
    half.loop_cycle(first).unwrap().len()
}

/// **A steep cut whose wall faces each hold four crossings pairs them
/// along the section ellipse.** The unit cylinder of height 2.5 with
/// its seams turned to `π/2 + 0.05`, cut through `(0, 0, 1.25)` at tilt
/// 1.1, both ways round: the plane crosses both caps and both seams, so
/// each wall face holds two cap crossings and two seam crossings. Each
/// half's section is ONE counter-clockwise face with no rings, of four
/// vertices: the cap crossings, since each half's wall pieces merge
/// across the seams and the seam crossings join away, and the halves,
/// swapped by the half-turn about the cylinder's centre, each hold
/// half its volume. Pairing the two cap crossings of one wall face
/// with each other instead chords the arc beyond the cap, and the
/// section comes back as the whole ellipse plus two clockwise 2-gons
/// cancelling it.
#[test]
fn a_steep_cut_through_both_seams_is_one_four_vertex_section_face() {
    let cylinder = turned_cylinder(core::f64::consts::FRAC_PI_2 + 0.05, 2.5);
    for flip in [false, true] {
        let plane = tilted(1.25, 1.1, flip);
        for (side, half) in ["below", "above"].into_iter().zip(halves_at_rest(
            "the turned cylinder",
            &cylinder,
            &plane,
        )) {
            let what = format!("flipped {flip} {side}");
            let faces = section_faces(&half, &plane);
            assert_eq!(sections(&half, &plane), vec![(true, 0)], "{what}");
            assert_eq!(outline_len(&half, faces[0]), 4, "{what}: the outline");
            let half_volume = core::f64::consts::PI * 1.25;
            assert!(
                (volume(&half) - half_volume).abs() < 1e-4,
                "{what}: volume {} against {half_volume}",
                volume(&half)
            );
        }
    }
}

/// **Every steep pose of the cylinder is one section face per half.**
/// Seams turned to `0`, `1.0`, `π/2 ± 0.05`; tilts 0.9 to 1.3 through
/// the centre, both ways round. Every half is at rest, its section is
/// one counter-clockwise face with no rings, and it holds half the
/// cylinder's volume.
#[test]
fn every_steep_pose_of_the_cylinder_is_one_section_face_per_half() {
    use core::f64::consts::{FRAC_PI_2, PI};
    for turn in [0.0, 1.0, FRAC_PI_2 - 0.05, FRAC_PI_2 + 0.05] {
        let cylinder = turned_cylinder(turn, 2.5);
        for t in [0.9, 1.1, 1.3] {
            for flip in [false, true] {
                let what = format!("seams at {turn}, tilt {t}, flipped {flip}");
                let plane = tilted(1.25, t, flip);
                for (side, half) in ["below", "above"]
                    .into_iter()
                    .zip(halves_at_rest(&what, &cylinder, &plane))
                {
                    assert_eq!(sections(&half, &plane), vec![(true, 0)], "{what} {side}");
                    assert!(
                        (volume(&half) - PI * 1.25).abs() < 1e-4,
                        "{what} {side}: volume {}",
                        volume(&half)
                    );
                }
            }
        }
    }
}

/// **A plane through a seam's corner on a cap pairs the wall faces'
/// crossings along the ellipse too.** The turned cylinder cut by planes
/// through a seam's end on the top or bottom cap, tilted about `y`,
/// both ways round: the corner is a crossing both wall faces share,
/// and the far wall face holds four. Each half's section is one
/// counter-clockwise face. (Pairing by the sweep's order chords the
/// far face across the arc beyond the cap at each of these poses, and
/// a clockwise face cancels it.)
#[test]
fn a_plane_through_a_seam_corner_is_one_section_face_per_half() {
    use core::f64::consts::FRAC_PI_2;
    for (turn, z, t) in [
        (FRAC_PI_2 + 0.05, 2.5, 1.4f64),
        (FRAC_PI_2 + 0.05, 0.0, 1.4),
        (1.0, 2.5, 1.4),
        (1.0, 0.0, 1.1),
    ] {
        let cylinder = turned_cylinder(turn, 2.5);
        for flip in [false, true] {
            let s = if flip { -1.0 } else { 1.0 };
            let plane = topo::test_support::split_plane(
                Point3::new(turn.cos(), turn.sin(), z),
                Vec3::new(t.sin(), 0.0, t.cos()) * s,
                tol(),
            );
            let what = format!("seams at {turn}, corner at z = {z}, tilt {t}, flipped {flip}");
            for (side, half) in ["below", "above"]
                .into_iter()
                .zip(halves_at_rest(&what, &cylinder, &plane))
            {
                assert_eq!(sections(&half, &plane), vec![(true, 0)], "{what} {side}");
            }
        }
    }
}

/// **A bore whose wall faces each hold four crossings pairs them along
/// the bore's section ellipse too.** The unit cylinder of height 1
/// bored concentrically at radius 0.4, turned about its axis so the
/// bore's seams sit at `turn` and `turn + π`, cut through `(0, 0, 0.5)`
/// at tilt 1.1, both ways round. With the seams near `±π/2` each bore
/// wall face (sense `false`, its outward normal into the bore) holds
/// both cap crossings on its side and both seam crossings. The bore's
/// section runs out through both caps, so each half's section is two
/// counter-clockwise faces with no rings — the outline less the bore,
/// cut apart by the cap chords — and each half holds half the tube.
/// Pairing a bore face's two cap crossings with each other instead
/// returns the outline as one face ringed by the bore's whole ellipse,
/// with two clockwise faces cancelling the parts past the caps.
#[test]
fn a_bore_cut_out_through_both_caps_pairs_its_crossings_along_its_ellipse() {
    use core::f64::consts::{FRAC_PI_2, PI};
    let a = 0.4;
    for (outer_phi, turn) in [(0.0, FRAC_PI_2 + 0.05), (0.0, FRAC_PI_2 - 0.05), (0.3, 1.0)] {
        let map = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), turn);
        let tube = topo::transform_rigid(
            &bored_cylinder(a, 0.0, outer_phi, tol()),
            &geom_core::test_support::rigid(&map, tol()),
        )
        .unwrap();
        for flip in [false, true] {
            let plane = tilted(0.5, 1.1, flip);
            let what = format!("tube with its bore seams at {turn}, flipped {flip}");
            for (side, half) in ["below", "above"]
                .into_iter()
                .zip(halves_at_rest(&what, &tube, &plane))
            {
                assert_eq!(
                    sections(&half, &plane),
                    vec![(true, 0), (true, 0)],
                    "{what} {side}"
                );
                let half_volume = PI * (1.0 - a * a) * 0.5;
                assert!(
                    (volume(&half) - half_volume).abs() < 1e-4,
                    "{what} {side}: volume {} against {half_volume}",
                    volume(&half)
                );
            }
        }
    }
}

/// **A thin tube cut at a tilt is one annular face per half.** The unit
/// cylinder bored concentrically at radius `a` up to `0.9`, cut at
/// tilts 0.1 and 0.3: the bore's elliptic section nests in the
/// cylinder's because the separation reads the hole's true reach (the
/// largest singular value), not the `√2`-loose sum of its semi-axes,
/// which left `a ≥ 0.75` un-nested. (Review R1/R2.)
#[test]
fn a_thin_tube_cut_at_a_tilt_is_one_annular_face_per_half() {
    for a in [0.75, 0.8, 0.9] {
        let body = bored_cylinder(a, 0.0, 0.37, tol());
        for t in [0.1, 0.3] {
            let what = format!("tube bored at {a}, tilt {t}");
            let plane = tilted(0.5, t, false);
            for (side, half) in ["below", "above"]
                .into_iter()
                .zip(halves_at_rest(&what, &body, &plane))
            {
                assert_eq!(sections(&half, &plane), vec![(true, 1)], "{what} {side}");
            }
        }
    }
}

/// **A plane through a notch's tip splits exactly.** The block
/// `[0, 4]² × [0, 2]` less a V-notch whose tip line is `x = 2, y = 2`,
/// alone and with a second notch (tip line `x = 1, y = 2`) beside it,
/// cut by planes through the tips' bottom corners and tilted back over
/// the block. The plane meets each notch only at its tip's bottom
/// corner, a reflex vertex whose three edges read Above and whose
/// reflex bisector reads Below: the splitter's whole-orbit strut. Both
/// halves pass tiers 2 and 3; the below half is the notch-free wedge
/// `y < 2 − t·z` of the block, `4·(4 − 2t)` for the tilt `t`, and the
/// above half is the rest.
#[test]
fn a_plane_through_a_notch_tip_splits_exactly() {
    let block = brick(Point3::new(0.0, 0.0, 0.0), Point3::new(4.0, 4.0, 2.0));
    let notch = [(1.0, 5.0), (2.0, 2.0), (3.0, 5.0)].map(|(x, y)| Point2::new(x, y));
    let v = cut("notch", &block, &prism(&notch, -1.0, 3.0));
    let second = [(0.5, 4.5), (1.0, 2.0), (1.5, 4.5)].map(|(x, y)| Point2::new(x, y));
    let two = cut("second notch", &v, &prism(&second, -1.0, 3.0));
    for (name, body) in [("one notch", &v), ("two notches", &two)] {
        let whole = topo::test_support::pinned_volume(
            "the measured body",
            &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
            tol(),
        )
        .volume;
        if name == "one notch" {
            // The notch's part inside the block is the triangle
            // (4/3, 4) (2, 2) (8/3, 4), area 4/3, two high.
            assert!((whole - 88.0 / 3.0).abs() < 1e-12, "{name}: {whole}");
        }
        for (o, n, tilt) in [
            (Point3::new(0.0, 2.0, 0.0), Vec3::new(0.0, 1.0, 0.3), 0.3),
            (Point3::new(0.0, 1.0, 1.0), Vec3::new(0.0, 1.0, 1.0), 1.0),
        ] {
            let plane =
                topo::test_support::split_plane(o, n.normalize(), geom_core::Tol::witness());
            let what = format!("{name}, plane through {o:?}");
            let r = split(
                &sweep::test_support::finished("the operand", body.clone(), tol()),
                &plane,
                tol(),
            )
            .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let below_want = 4.0 * (4.0 - 2.0 * tilt);
            for (part, want, side) in [
                (&r.below, below_want, "below"),
                (&r.above, whole - below_want, "above"),
            ] {
                let b = part.body().unwrap_or_else(|| panic!("{what}: no {side}"));
                assert_eq!(validate_closed(b), Ok(()), "{what} {side}: tier 2");
                assert_eq!(
                    validate_geometric(b, tol()),
                    Ok(()),
                    "{what} {side}: tier 3"
                );
                let v = mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
                    .unwrap()
                    .met()
                    .expect("the pinned resolution is met")
                    .volume;
                assert!(
                    (v - want).abs() < 1e-12,
                    "{what} {side}: volume {v}, want {want}"
                );
            }
        }
    }
}

/// **A plane through the top corner of a pocket's or a hole's tip
/// splits exactly, and a hole's other ring is placed by its own
/// vertices.** The plane leans away from the tip edge, so it meets the
/// cut at that one vertex: the split threads its null edges through it
/// and the top face's ring is chorded into the section, never a
/// bystander. The hole's bottom ring, wholly on one side, is re-homed
/// into the half that holds it. The thin half is the wedge between the
/// plane and the block's side, `4·∫(0.4 + 0.3z)dz = 5.6`.
#[test]
fn a_plane_touching_a_pockets_tip_splits_exactly() {
    let block = brick(Point3::new(0.0, 0.0, 0.0), Point3::new(4.0, 4.0, 2.0));
    let diamond = [(2.0, 1.0), (3.0, 2.0), (2.0, 3.0), (1.0, 2.0)].map(|(x, y)| Point2::new(x, y));
    // The diamond's area is 2: a pocket one deep, a hole two.
    for (z0, label, cut_volume, ring) in [(1.0, "pocket", 2.0, 0), (-1.0, "hole", 4.0, 1)] {
        let body = sweep::test_support::finished(
            "the cut body",
            cut(label, &block, &prism(&diamond, z0, 3.0)),
            tol(),
        );
        let rest = 32.0 - cut_volume - 5.6;
        for (tip, n, below_want) in [
            (3.0, Vec3::new(1.0, 0.0, 0.3), rest),
            (1.0, Vec3::new(1.0, 0.0, -0.3), 5.6),
        ] {
            let plane = topo::test_support::split_plane(
                Point3::new(tip, 2.0, 2.0),
                n.normalize(),
                geom_core::Tol::witness(),
            );
            let what = format!("{label}, plane through its tip at x = {tip}");
            let r = split(&body, &plane, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            for (part, want, side) in [
                (&r.below, below_want, "below"),
                (&r.above, 32.0 - cut_volume - below_want, "above"),
            ] {
                let b = part.body().unwrap_or_else(|| panic!("{what}: no {side}"));
                assert_eq!(validate_closed(b), Ok(()), "{what} {side}: tier 2");
                assert_eq!(
                    validate_geometric(b, tol()),
                    Ok(()),
                    "{what} {side}: tier 3"
                );
                let v = volume(b);
                assert!(
                    (v - want).abs() < 1e-12,
                    "{what} {side}: volume {v}, want {want}"
                );
                let holds_the_cut = (want - rest).abs() < 1e-12;
                assert_eq!(
                    rings(b),
                    if holds_the_cut { ring } else { 0 },
                    "{what} {side}: rings"
                );
            }
        }
    }
}

/// Twice the signed area of a polygon's corners in `(u, v)`.
fn twice_area(polygon: &topo::SectionPolygon<f64>) -> f64 {
    let uv = polygon.uv();
    (0..uv.len())
        .map(|i| {
            let (a, b) = (uv[i], uv[(i + 1) % uv.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum()
}

/// **`plane_section` reports the U-cutter's section as one region, the
/// prongs its two holes**: the outline the block's `4 × 4` square
/// counter-clockwise, each hole a prong's `0.5 × 2` rectangle
/// clockwise.
#[test]
fn plane_section_of_the_u_cutter_is_one_region_with_two_holes() {
    let body = u_cut();
    let body = sweep::test_support::finished("the body", body, tol());
    for x in [3.0, 3.9] {
        let s = topo::plane_section(&body, &at_x(x), tol()).unwrap();
        assert_eq!(s.regions.len(), 1, "x = {x}: one region");
        let region = &s.regions[0];
        assert_eq!(twice_area(&region.outline), 32.0, "x = {x}: the outline");
        let holes: Vec<f64> = region.holes.iter().map(twice_area).collect();
        assert_eq!(holes, [-2.0, -2.0], "x = {x}: the prongs");
        for hole in &region.holes {
            assert!(
                hole.points()
                    .iter()
                    .all(|p| (p.y - 1.0).abs() <= 2.0 && (1.0..=3.0).contains(&p.z)),
                "x = {x}: a hole's corners are a prong's: {:?}",
                hole.points()
            );
        }
    }
}

/// **`plane_section` reports a bored body's section as one region, the
/// bore its hole**, for the flat and tilted cuts the split nests: every
/// corner of the hole lies on the bore, every corner of the outline
/// off it. The bore's circle has two corners, so its winding is read
/// on its arcs, not its corners' shoelace.
#[test]
fn plane_section_of_a_bored_body_is_one_region_with_the_bore_its_hole() {
    let cases = [
        (
            "cavity cut flat",
            bored_brick(0.0, 0.0, 1.0),
            (0.0, 0.0, 1.0),
            tilted(1.25, 0.0, false),
        ),
        (
            "cavity cut at tilt 0.3",
            bored_brick(0.0, 0.0, 1.0),
            (0.0, 0.0, 1.0),
            tilted(1.25, 0.3, false),
        ),
        (
            "off-centre cavity cut flat",
            bored_brick(0.8, 0.0, 1.0),
            (0.8, 0.0, 1.0),
            tilted(1.25, 0.0, false),
        ),
        (
            "bored cylinder cut at tilt 0.3",
            bored_cylinder(0.3, 0.2, 0.37, tol()),
            (0.2, 0.0, 0.3),
            tilted(0.5, 0.3, false),
        ),
    ];
    for (what, body, (cx, cy, r), plane) in cases {
        let s = topo::plane_section(
            &sweep::test_support::finished("the operand", body.clone(), tol()),
            &plane,
            tol(),
        )
        .unwrap();
        assert_eq!(s.regions.len(), 1, "{what}: one region");
        let region = &s.regions[0];
        assert_eq!(region.holes.len(), 1, "{what}: the bore is the one hole");
        let on_bore = |p: &Point3<f64>| ((p.x - cx).hypot(p.y - cy) - r).abs() < 1e-9;
        assert!(
            region.holes[0].points().iter().all(on_bore),
            "{what}: the hole's corners lie on the bore: {:?}",
            region.holes[0].points()
        );
        assert!(
            !region.outline.points().iter().any(on_bore),
            "{what}: the outline's corners lie off the bore: {:?}",
            region.outline.points()
        );
    }
}

/// **An island inside a hole is a region of its own**, holding the hole
/// inside it: the grooved block of
/// `a_hole_in_an_island_in_a_hole_goes_to_the_island`, sliced flat at
/// `z = 2`, is the square holed by the groove and the island's disc
/// holed by the bore.
#[test]
fn plane_section_puts_a_hole_in_an_island_in_the_islands_region() {
    let block = brick(Point3::new(-3.0, -3.0, 0.0), Point3::new(3.0, 3.0, 4.0));
    let grooved = finished(
        "the grooved block",
        cut("groove", &block, &rod(Point2::new(0.0, 0.0), 2.0, 1.0, 5.0)),
        tol(),
    );
    let island = finished(
        "the island",
        rod(Point2::new(0.0, 0.0), 1.0, 0.5, 4.5),
        tol(),
    );
    let islanded = match topo::union(&grooved, &island, tol()) {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("the island unites: {:?}", other.err()),
    };
    let body = cut(
        "bore",
        &islanded,
        &rod(Point2::new(0.0, 0.0), 0.5, -1.0, 5.0),
    );
    let body = sweep::test_support::finished("the body", body, tol());
    let s = topo::plane_section(&body, &tilted(2.0, 0.0, false), tol()).unwrap();
    let radius = |p: &Point3<f64>| p.x.hypot(p.y);
    let mut regions: Vec<(usize, Vec<f64>)> = s
        .regions
        .iter()
        .map(|r| {
            let holes = r.holes.iter().flat_map(|h| h.points().iter().map(radius));
            (r.outline.points().len(), holes.collect())
        })
        .collect();
    regions.sort_by_key(|r| r.0);
    assert_eq!(regions.len(), 2, "the square and the island: {regions:?}");
    let island_holes = &regions[0].1;
    let square_holes = &regions[1].1;
    assert!(
        island_holes.iter().all(|&r| (r - 0.5).abs() < 1e-9) && !island_holes.is_empty(),
        "the island holds the bore: {regions:?}"
    );
    assert!(
        square_holes.iter().all(|&r| (r - 2.0).abs() < 1e-9) && !square_holes.is_empty(),
        "the square holds the groove: {regions:?}"
    );
}

/// **The steep cut through both seams slices to one region.** The
/// turned cylinder of
/// `a_steep_cut_through_both_seams_is_one_four_vertex_section_face`:
/// `plane_section` reads one region, its outline the six crossings, with
/// no holes. (Chording a wall face across the arc outside it makes two
/// clockwise polygons touching the outline, which no region can state,
/// and the slice refuses `UnplacedHole`.)
#[test]
fn plane_section_of_the_steep_cut_through_both_seams_is_one_region() {
    let cylinder = turned_cylinder(core::f64::consts::FRAC_PI_2 + 0.05, 2.5);
    let cylinder = sweep::test_support::finished("the cylinder", cylinder, tol());
    for flip in [false, true] {
        let s = topo::plane_section(&cylinder, &tilted(1.25, 1.1, flip), tol())
            .unwrap_or_else(|e| panic!("flipped {flip}: {e:?}"));
        let shape: Vec<_> = s
            .regions
            .iter()
            .map(|r| (r.outline.points().len(), r.holes.len()))
            .collect();
        assert_eq!(shape, vec![(6, 0)], "flipped {flip}");
    }
}

/// **A section's arcs enclose their area**: `SectionPolygon::area`
/// reads each polygon on its edges' carriers, so a bore's circle — two
/// corners, whose shoelace is 0 — encloses `−π r² / cos t` (a hole),
/// the bored cylinder's outline `π / cos t`, and each region its
/// outline less its holes. `t` is the plane's tilt from the bore axis.
#[test]
fn plane_section_areas_read_the_arcs() {
    use core::f64::consts::PI;
    let cases = [
        ("brick flat", bored_brick(0.0, 0.0, 1.0), 0.0, 16.0, 1.0),
        ("brick at 0.3", bored_brick(0.0, 0.0, 1.0), 0.3, 16.0, 1.0),
        ("brick at 0.5", bored_brick(0.8, 0.0, 0.5), 0.5, 16.0, 0.5),
        (
            "cylinder flat",
            bored_cylinder(0.3, 0.2, 0.37, tol()),
            0.0,
            PI,
            0.3,
        ),
        (
            "cylinder at 0.3",
            bored_cylinder(0.3, 0.2, 0.37, tol()),
            0.3,
            PI,
            0.3,
        ),
    ];
    for (what, body, t, outline, r) in cases {
        let z = if what.starts_with("brick") { 1.25 } else { 0.5 };
        let s = topo::plane_section(
            &sweep::test_support::finished("the operand", body.clone(), tol()),
            &tilted(z, t, false),
            tol(),
        )
        .unwrap();
        assert_eq!(s.regions.len(), 1, "{what}: one region");
        let region = &s.regions[0];
        assert_eq!(region.holes.len(), 1, "{what}: one hole");
        let (want_outline, want_hole) = (outline / t.cos(), -PI * r * r / t.cos());
        let (got_outline, got_hole) = (region.outline.area(), region.holes[0].area());
        assert!(
            (got_outline - want_outline).abs() < 1e-12,
            "{what}: the outline encloses {got_outline}, want {want_outline}"
        );
        assert!(
            (got_hole - want_hole).abs() < 1e-12,
            "{what}: the hole encloses {got_hole}, want {want_hole}"
        );
        assert!(
            (region.area() - (want_outline + want_hole)).abs() < 1e-12,
            "{what}: the region encloses {}, want {}",
            region.area(),
            want_outline + want_hole
        );
        for polygon in std::iter::once(&region.outline).chain(&region.holes) {
            assert_eq!(
                polygon.edges().len(),
                polygon.uv().len(),
                "{what}: an edge per corner"
            );
            for (i, edge) in polygon.edges().iter().enumerate() {
                let topo::SectionEdge::Arc {
                    center,
                    a,
                    b,
                    start,
                    end,
                } = *edge
                else {
                    continue;
                };
                let at = |th: f64| center + a * th.cos() + b * th.sin();
                let (p, q) = (polygon.uv()[i], polygon.uv()[(i + 1) % polygon.uv().len()]);
                assert!(
                    (at(start) - p).norm() < 1e-12 && (at(end) - q).norm() < 1e-12,
                    "{what}: arc {i} runs from its corner to the next: {:?} → {:?}, \
                     corners {p:?} → {q:?}",
                    at(start),
                    at(end)
                );
            }
        }
    }
}

/// **A section mixing segments and arcs encloses its area**: the steep
/// cut of `plane_section_of_the_steep_cut_through_both_seams_is_one_region`
/// crosses both caps (two segments) and both walls (four ellipse arcs,
/// split at the seams). Its region projects onto the cylinder's base as
/// the unit disc's strip `|x| ≤ a`, `a = 1.25 / tan t`, of area
/// `2 (a √(1 − a²) + asin a)`, and the plane meets that at `1 / cos t`.
#[test]
fn plane_section_area_of_the_steep_cut_reads_segments_and_arcs() {
    let t = 1.1_f64;
    let a = 1.25 / t.tan();
    let want = 2.0 * (a * (1.0 - a * a).sqrt() + a.asin()) / t.cos();
    let cylinder = turned_cylinder(core::f64::consts::FRAC_PI_2 + 0.05, 2.5);
    let cylinder = sweep::test_support::finished("the cylinder", cylinder, tol());
    for flip in [false, true] {
        let s = topo::plane_section(&cylinder, &tilted(1.25, t, flip), tol()).unwrap();
        let [region] = &s.regions[..] else {
            panic!("flipped {flip}: one region, got {}", s.regions.len());
        };
        let kinds: Vec<bool> = region
            .outline
            .edges()
            .iter()
            .map(|e| matches!(e, topo::SectionEdge::Arc { .. }))
            .collect();
        assert_eq!(
            kinds.iter().filter(|&&arc| arc).count(),
            4,
            "flipped {flip}: four wall arcs and two cap segments, {kinds:?}"
        );
        let got = region.area();
        assert!(
            (got - want).abs() < 1e-12,
            "flipped {flip}: the region encloses {got}, want {want}"
        );
    }
}

/// **At `Interval` the section's area encloses the closed form**: the
/// bored cylinder of `plane_section_areas_read_the_arcs`, built and cut
/// in the certified lane. The fixture's data are the `f64` roundings of
/// its closed form, so the enclosure is asked to a few thousand ulps: a
/// wall's section is held on its arc, and its anchor and the parameters
/// read from it carry its principal frame's enclosure (measured 1.3e-12
/// on the outline, against 1.7e-13 where the section was held at its
/// centre).
#[test]
fn plane_section_areas_enclose_the_closed_form_at_interval() {
    use crate::common::interval::{iv, p2, p3, v3};
    use core::f64::consts::PI;
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let (phi, t) = (0.37_f64, 0.3_f64);
    let outer = profile::test_support::bulge_loop(vec![
        (p2(phi.cos(), phi.sin()), iv(1.0)),
        (p2(-phi.cos(), -phi.sin()), iv(1.0)),
    ]);
    let inner = profile::test_support::bulge_loop(vec![
        (p2(0.5, 0.0), iv(-1.0)),
        (p2(-0.1, 0.0), iv(-1.0)),
    ]);
    let body = sweep::test_support::extruded(
        profile::SketchPlane::<Interval>::xy(),
        vec![outer, inner],
        iv(1.0),
        tol(),
    );
    let body = sweep::test_support::finished("the body", body, tol());
    let plane = topo::test_support::split_plane(
        p3(0.0, 0.0, 0.5),
        v3(t.sin(), 0.0, t.cos()),
        Tol::witness(),
    );
    let s = topo::plane_section(&body, &plane, tol()).unwrap();
    let [region] = &s.regions[..] else {
        panic!("one region, got {}", s.regions.len());
    };
    let [hole] = &region.holes[..] else {
        panic!("one hole, got {}", region.holes.len());
    };
    for (what, got, want) in [
        ("outline", region.outline.area(), PI / t.cos()),
        ("hole", hole.area(), -PI * 0.09 / t.cos()),
    ] {
        let slack = 1e-14;
        assert!(
            got.lo() - slack <= want && want <= got.hi() + slack,
            "{what}: [{}, {}] encloses {want}",
            got.lo(),
            got.hi()
        );
        assert!(
            got.hi() - got.lo() < 4e-12,
            "{what}: [{}, {}] is too wide to be useful",
            got.lo(),
            got.hi()
        );
    }
}

/// A D-shaped prism — the arc of bulge `0.5` from `(−1, 0)` to
/// `(1, 0)` closed by its chord, extruded to height `1` — cut through
/// `(0, 0, 0.5)` at tilt `t = 0.3`, at scalar `T`: its one region's
/// area, its outline's arc count, and the closed form. The section is
/// one ellipse arc whose span is not `π` and one segment, so the arc's
/// `sin Δ` is the whole of its bulge's correction: nothing cancels it.
/// The arc spans `θ = 4 atan 0.5` of a circle of radius `1 / sin(θ/2)`,
/// cutting off `R² (θ − sin θ) / 2`, and the plane meets the prism's
/// cross-section at `1 / cos t`.
fn tilted_cut_of_a_d_prism<T: geom_core::Decide + topo::AtRestPolicy>() -> (T, usize, f64) {
    let (bulge, t) = (0.5_f64, 0.3_f64);
    let p2 = |x: f64, y: f64| Point2::new(x, y).map(T::from_f64);
    let d = profile::test_support::bulge_loop(vec![
        (p2(-1.0, 0.0), T::from_f64(bulge)),
        (p2(1.0, 0.0), T::from_f64(0.0)),
    ]);
    let prism = sweep::test_support::extruded(
        profile::SketchPlane::<T>::xy(),
        vec![d],
        T::from_f64(1.0),
        tol(),
    );
    let prism = sweep::test_support::finished("the prism", prism, tol());
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.0, 0.5).map(T::from_f64),
        Vec3::new(t.sin(), 0.0, t.cos()).map(T::from_f64),
        Tol::witness(),
    );
    let s = topo::plane_section(&prism, &plane, tol())
        .unwrap_or_else(|e| panic!("{}: {e:?}", core::any::type_name::<T>()));
    let [region] = &s.regions[..] else {
        panic!("one region, got {}", s.regions.len());
    };
    assert!(region.holes.is_empty(), "no holes");
    let arcs = region
        .outline
        .edges()
        .iter()
        .filter(|e| matches!(e, topo::SectionEdge::Arc { .. }))
        .count();
    let theta = 4.0 * bulge.atan();
    let radius = 1.0 / (theta / 2.0).sin();
    let want = radius * radius * (theta - theta.sin()) / 2.0 / t.cos();
    (region.area(), arcs, want)
}

/// **An arc whose bulge nothing cancels reads its area, at `f64` and
/// at `Interval`** ([`tilted_cut_of_a_d_prism`]): the bored rows' rings
/// are whole conics, whose arcs' `sin Δ` terms cancel, so this row is
/// what holds the bulge's `sin Δ` — and at `Interval` its enclosure —
/// end to end. The `Interval` fixture's data are the `f64` roundings of
/// its closed form, so the enclosure is asked to a few ulps.
#[test]
fn plane_section_area_of_an_uncancelled_arc_at_f64_and_interval() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let (got, arcs, want) = tilted_cut_of_a_d_prism::<f64>();
    assert_eq!(arcs, 1, "f64: one wall arc");
    assert!(
        (got - want).abs() < 1e-12,
        "f64: the region encloses {got}, want {want}"
    );
    let (got, arcs, want) = tilted_cut_of_a_d_prism::<Interval>();
    assert_eq!(arcs, 1, "Interval: one wall arc");
    let slack = 1e-14;
    assert!(
        got.lo() - slack <= want && want <= got.hi() + slack,
        "Interval: [{}, {}] encloses {want}",
        got.lo(),
        got.hi()
    );
    assert!(
        got.hi() - got.lo() < 1e-12,
        "Interval: [{}, {}] is too wide to be useful",
        got.lo(),
        got.hi()
    );
}

/// The unit cylinder `x² + y² ≤ 1`, `0 ≤ z ≤ 1` at scalar `T`, its
/// two seams at azimuths `phi` and `phi + π`, cut by the plane through
/// `origin` with normal `n`.
fn cylinder_section<T: geom_core::Decide + topo::AtRestPolicy>(
    phi: f64,
    origin: Point3<f64>,
    n: Vec3<T>,
) -> Result<topo::Section<T>, topo::SectionError<T>> {
    let p2 = |x: f64, y: f64| Point2::new(x, y).map(T::from_f64);
    let (c, s) = (phi.cos(), phi.sin());
    let disc = profile::test_support::bulge_loop(vec![
        (p2(c, s), T::from_f64(1.0)),
        (p2(-c, -s), T::from_f64(1.0)),
    ]);
    let cylinder = sweep::test_support::extruded(
        profile::SketchPlane::<T>::xy(),
        vec![disc],
        T::from_f64(1.0),
        tol(),
    );
    let cylinder = sweep::test_support::finished("the cylinder", cylinder, tol());
    let plane = topo::test_support::split_plane(origin.map(T::from_f64), n, tol());
    topo::plane_section(&cylinder, &plane, tol())
}

/// **A steep cut through a cylinder's two caps answers at `f64` and at
/// `Interval`, whichever coordinate plane its normal lies in and
/// wherever the seams are.** The plane through the axis's midpoint at
/// tilt `t` from the axis meets each cap in a chord at `0.5·cot t` from
/// the axis, so the section is the strip `|s| ≤ 0.5·cot t` of the unit
/// disc seen at `1 / cos t`. Each chord's two crossings are a chord
/// apart and share every coordinate but the one along the chord. With
/// the normal in a coordinate plane, an order frame built from an axis
/// would be perpendicular to that chord, a tie the interval lane cannot
/// certify; the join's frame for such a plane is oblique.
#[test]
fn a_steep_cut_through_a_cylinders_caps_answers_at_f64_and_interval() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let mid = Point3::new(0.0, 0.0, 0.5);
    for t in [0.9_f64, 1.2, 1.4] {
        let x0 = 0.5 / t.tan();
        let want = 2.0 * (x0 * (1.0 - x0 * x0).sqrt() + x0.asin()) / t.cos();
        for (frame, n) in [
            ("xz", Vec3::new(t.sin(), 0.0, t.cos())),
            ("yz", Vec3::new(0.0, t.sin(), t.cos())),
        ] {
            for phi in [0.0, 0.7] {
                let what = format!("normal in {frame}, tilt {t}, seams at {phi}");
                let s = cylinder_section::<f64>(phi, mid, n).unwrap_or_else(|e| {
                    panic!(
                        "{what}, f64: {e_at}",
                        e_at = e.render(geom_brep::recourse::Reading::Build)
                    )
                });
                let [region] = &s.regions[..] else {
                    panic!("{what}, f64: one region, got {}", s.regions.len());
                };
                let got = region.area();
                assert!(
                    (got - want).abs() < 1e-12,
                    "{what}, f64: the section's area is {got}, want {want}"
                );
                let s = cylinder_section::<Interval>(
                    phi,
                    mid,
                    n.map(<Interval as geom_core::Real>::from_f64),
                )
                .unwrap_or_else(|e| {
                    panic!(
                        "{what}, Interval: {e_at}",
                        e_at = e.render(geom_brep::recourse::Reading::Build)
                    )
                });
                let [region] = &s.regions[..] else {
                    panic!("{what}, Interval: one region, got {}", s.regions.len());
                };
                let got = region.area();
                assert!(
                    got.lo() - 1e-14 <= want && want <= got.hi() + 1e-14,
                    "{what}, Interval: [{}, {}] encloses {want}",
                    got.lo(),
                    got.hi()
                );
                assert!(
                    got.hi() - got.lo() < 1e-12,
                    "{what}, Interval: [{}, {}] is too wide to be useful",
                    got.lo(),
                    got.hi()
                );
            }
        }
    }
}

/// **A plane normal with a component the interval lane cannot call zero
/// or not still cuts**: the join asks nothing of the normal's
/// coordinates. The unit cylinder cut through its axis's midpoint, the
/// normal's x straddling zero, beside a definite y (an ellipse) and
/// beside an exact zero (a disc within the straddle). Red at the disc
/// where the join asks whether the plane is square to an axis.
#[test]
fn a_normal_straddling_zero_in_one_component_still_cuts_at_interval() {
    use geom_core::{Interval, Real};
    for (y, want) in [
        (0.3, core::f64::consts::PI * 1.09_f64.sqrt()),
        (0.0, core::f64::consts::PI),
    ] {
        let n = Vec3::new(
            Interval::from_bounds(-1e-18, 1e-18),
            Interval::from_f64(y),
            Interval::from_f64(1.0),
        );
        let s =
            cylinder_section::<Interval>(0.0, Point3::new(0.0, 0.0, 0.5), n).unwrap_or_else(|e| {
                panic!(
                    "n_y = {y}: the cut refused: {}",
                    e.render(geom_brep::recourse::Reading::Build)
                )
            });
        encloses(&format!("n_y = {y}"), &s, want);
    }
}

/// `s` is one region whose area encloses `want`.
fn encloses(label: &str, s: &topo::Section<geom_core::Interval>, want: f64) {
    use geom_core::test_support::RawEnds as _;
    let [region] = &s.regions[..] else {
        panic!("{label}: one region, got {}", s.regions.len());
    };
    let got = region.area();
    assert!(
        got.lo() - 1e-9 <= want && want <= got.hi() + 1e-9 && got.hi() - got.lo() < 1e-6,
        "{label}: [{}, {}] encloses {want}",
        got.lo(),
        got.hi()
    );
}

/// **Two crossings of different faces that share a coordinate of the
/// plane in truth are no question**: the unit cylinder cut along its
/// axis at `x = 0.3`, where each bottom crossing has a top one at its
/// `y`, computed twice; and by planes on the great circles
/// `n_x = 2n_y` and `n_y = 0`, along which a cap's two crossings lie
/// square to one axis of the plane or another. Red wherever the join
/// orders crossings by coordinates: the interval lane cannot tell the
/// two apart.
#[test]
fn crossings_that_share_a_coordinate_cut_at_interval() {
    use geom_core::{Interval, Real};
    let cap_free = |n: Vec3<f64>| core::f64::consts::PI * n.norm() / n.z.abs();
    let (steep, flat) = (Vec3::new(2.0, 1.0, 1.0), Vec3::new(0.2, 0.1, 1.0));
    for (label, origin, n, want) in [
        (
            "along the axis",
            Point3::new(0.3, 0.0, 0.5),
            Vec3::new(1.0, 0.0, 0.0),
            Some(2.0 * 0.91_f64.sqrt()),
        ),
        (
            "n_x = 2n_y, through both caps",
            Point3::new(0.0, 0.0, 0.5),
            steep,
            None,
        ),
        (
            "n_x = 2n_y, between the caps",
            Point3::new(0.0, 0.0, 0.5),
            flat,
            Some(cap_free(flat)),
        ),
        (
            "n_y = 0, through both caps",
            Point3::new(0.0, 0.0, 0.5),
            Vec3::new(2.0, 0.0, 1.0),
            None,
        ),
    ] {
        let at_f64 = cylinder_section::<f64>(0.0, origin, n).expect("f64 answers");
        let [region] = &at_f64.regions[..] else {
            panic!("{label}: one region at f64, got {}", at_f64.regions.len());
        };
        let want = want.unwrap_or_else(|| region.area());
        assert!(
            (region.area() - want).abs() < 1e-9,
            "{label}: {}",
            region.area()
        );
        let s = cylinder_section::<Interval>(0.0, origin, n.map(Interval::from_f64))
            .unwrap_or_else(|e| {
                panic!("{label}: {}", e.render(geom_brep::recourse::Reading::Build))
            });
        encloses(label, &s, want);
    }
}

/// **A cut parallel to a cylinder's axis answers whichever axis the
/// cylinder runs along**: the radius-1 cylinder of length `2.5` along
/// x, y and z, its seams turned three ways, cut at `c` from the axis by
/// a plane at azimuth `phi` about it. The section is two rulings, one
/// wall face holding all four crossings in some poses; it is the
/// `2√(1 − c²) × 2.5` rectangle, and both halves build. The join pairs
/// each ruling's two crossings along it, whatever order the sweep
/// meets them in: along x the order's first key runs along the
/// rulings, and meets the two crossings of one rim in turn.
#[test]
fn an_axis_parallel_cut_of_a_cylinder_along_any_axis_pairs_each_ruling() {
    use core::f64::consts::PI;
    let h = 2.5;
    for (axis, sketch) in [
        ("x", profile::SketchPlane::<f64>::yz()),
        ("y", profile::SketchPlane::<f64>::zx()),
        ("z", profile::SketchPlane::<f64>::xy()),
    ] {
        for turn in [PI / 2.0 + 0.05, 0.0, 1.0] {
            let disc = profile::test_support::bulge_loop(vec![
                (Point2::new(turn.cos(), turn.sin()), 1.0),
                (Point2::new(-turn.cos(), -turn.sin()), 1.0),
            ]);
            let body = sweep::test_support::extruded(sketch, vec![disc], h, tol());
            let body = finished("the cylinder", body, tol());
            for c in [0.3_f64, -0.7] {
                for phi in [0.0_f64, 1.3] {
                    let (a, b) = (phi.cos(), phi.sin());
                    let (origin, n) = match axis {
                        "x" => (Point3::new(1.0, c * a, c * b), Vec3::new(0.0, a, b)),
                        "y" => (Point3::new(c * b, 1.0, c * a), Vec3::new(b, 0.0, a)),
                        _ => (Point3::new(c * a, c * b, 1.0), Vec3::new(a, b, 0.0)),
                    };
                    let what = format!("along {axis}, seams at {turn:.3}, c {c}, phi {phi}");
                    let plane = topo::test_support::split_plane(origin, n, tol());
                    split(&body, &plane, tol()).unwrap_or_else(|e| {
                        panic!(
                            "{what}: split: {e_at}",
                            e_at = e.render(geom_brep::recourse::Reading::Build)
                        )
                    });
                    let s = topo::plane_section(&body, &plane, tol()).unwrap_or_else(|e| {
                        panic!(
                            "{what}: section: {e_at}",
                            e_at = e.render(geom_brep::recourse::Reading::Build)
                        )
                    });
                    let [region] = &s.regions[..] else {
                        panic!("{what}: one region, got {}", s.regions.len());
                    };
                    let want = 2.0 * (1.0 - c * c).sqrt() * h;
                    assert!(
                        (region.area() - want).abs() < 1e-12,
                        "{what}: the section's area is {}, want {want}",
                        region.area()
                    );
                }
            }
        }
    }
}

/// Each ellipse edge of `half` as its carrier and parameter window,
/// written out bit for bit.
fn ellipse_arcs(half: &Body<f64>) -> Vec<(String, (f64, f64), String)> {
    half.edges()
        .filter_map(|(_, e)| half.get_curve_geom(e.curve)?.certified())
        .filter(|c| matches!(c.carrier(), geom::Curve3::Ellipse(..)))
        .map(|c| {
            let back = c.carrier().reversed();
            (
                format!("{:?}", c.carrier()),
                c.params(),
                format!("{back:?}"),
            )
        })
        .collect()
}

/// **A section segment across a ringed wall is one curve on both
/// sides.** The drum of radius 1 about the y axis, pocketed by the bar
/// `[−0.3, 0.3]² × [0.5, 2]` through its wall at `+z`: the wall's band
/// there carries the pocket's mouth as a ring. A tilted plane crosses
/// that band from seam to mouth and from mouth to seam, so the join
/// reaches the ring across loops (`mekr`) on a cylinder face: the
/// section passes through the mouth, and neither half's wall keeps a
/// ring. Each of the section's wall arcs the below half keeps is, bit
/// for bit, an arc the above half keeps, as it stands or run back: the two
/// chords of one segment are minted on the one curve its join computed. The
/// halves hold the drum less the pocket, `∫√(1 − x²) − ½` over the
/// bar's section, within their certified volume pads — a check on the
/// halves, not on the chords: a second chord decided apart from the
/// first misses it by far less than the pads.
#[test]
fn a_split_across_a_ringed_wall_mints_each_segment_on_one_curve() {
    use core::f64::consts::PI;
    let drum = finished(
        "the drum",
        sweep::test_support::revolved_about_y(
            vec![
                (Point2::new(0.0, -1.0), 0.0),
                (Point2::new(1.0, -1.0), 0.0),
                (Point2::new(1.0, 1.0), 0.0),
                (Point2::new(0.0, 1.0), 0.0),
            ],
            sweep::Revolution::Full,
            tol(),
        ),
        tol(),
    );
    let half = 0.3;
    let bar = finished(
        "the bar",
        topo::test_support::brick::<f64>((-half, half), (-half, half), (0.5, 2.0), tol()),
        tol(),
    );
    let body = topo::boolean::subtract(&drum, &bar, tol())
        .unwrap()
        .body()
        .expect("the pocketed drum holds material")
        .body
        .clone();
    let ringed_walls = body
        .faces()
        .filter(|(fk, _)| matches!(body.face_surface(*fk), Ok(geom::Surface::Cylinder { .. })))
        .filter(|(_, f)| !f.rings.is_empty())
        .count();
    assert_eq!(
        ringed_walls, 1,
        "the pocket's mouth is a ring of one wall band"
    );
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.1, 0.0),
        Vec3::new(0.2, 1.0, 0.1),
        tol(),
    );
    let [below, above] = halves_at_rest("the pocketed drum", &body, &plane);
    for (side, h) in [("below", &below), ("above", &above)] {
        let ringed = h
            .faces()
            .filter(|(fk, f)| {
                matches!(h.face_surface(*fk), Ok(geom::Surface::Cylinder { .. }))
                    && !f.rings.is_empty()
            })
            .count();
        assert_eq!(
            ringed, 0,
            "{side}: the join took the mouth into a wall's outer loop"
        );
        let on_mouth = h
            .vertices()
            .filter_map(|(_, v)| h.get_point(v.point))
            .filter(|p| {
                ((p.x.abs() - half).abs() < 1e-9)
                    && (p.x * p.x + p.z * p.z - 1.0).abs() < 1e-9
                    && (**p - plane.origin).dot(plane.normal.get()).abs() < 1e-9
            })
            .count();
        assert_eq!(
            on_mouth, 2,
            "{side}: the section crosses the mouth's two rulings"
        );
    }
    let pocket =
        2.0 * half * ((half * (1.0 - half * half).sqrt() + half.asin()) - 2.0 * half * 0.5);
    let [pb, pa] = [&below, &above].map(|h| {
        topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(h), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap()
    });
    let total = pb.enclosure.volume + pa.enclosure.volume;
    assert!(
        (total - (2.0 * PI - pocket)).abs() <= pb.enclosure.volume_pad + pa.enclosure.volume_pad,
        "the halves hold {total} ± {}, the drum less the pocket {}",
        pb.enclosure.volume_pad + pa.enclosure.volume_pad,
        2.0 * PI - pocket
    );
    let (lower, upper) = (ellipse_arcs(&below), ellipse_arcs(&above));
    assert_eq!(
        (lower.len(), upper.len()),
        (2, 2),
        "the section crosses the wall in two arcs: seam to mouth, mouth to seam"
    );
    for (carrier, (t0, t1), back) in &lower {
        assert!(
            upper.iter().any(|(c, (s0, s1), _)| {
                let span = [s0.to_bits(), s1.to_bits()];
                (c == carrier && span == [t0.to_bits(), t1.to_bits()])
                    || (c == back && span == [(-t1).to_bits(), (-t0).to_bits()])
            }),
            "the below arc {carrier} on [{t0}, {t1}] is no above arc, as it stands or run back: \
             {upper:?}"
        );
    }
}

/// **A seam corner's section faces are embedded beside their ellipse's
/// arcs, in every pose, at both scalars.** The halves of
/// [`a_plane_through_a_seam_corner_is_one_section_face_per_half`]: each
/// half's section face is a strip of a long ellipse (semi-axes up to
/// `1/cos 1.4` and 1) between two of its arcs and two cap chords, so
/// every point of the face lies between the ellipse's two semi-axes
/// from its centre. Each face's run from either arc is read off the
/// chords' points, and the chords cross the ellipse's inside. Asked
/// as built, turned, mirrored and a hundred units out
/// ([`crate::band_open_mixed_chain::door_in_every_pose`]); the corner
/// at `(cos 1, sin 1, ·)` is off the dyadic grid.
///
/// At `Interval` below `ε = 10⁻¹¹` a cap and the section face refuse
/// across their straight chord, as main refuses them, another reading's
/// (`work/embed/a-section-face-against-a-cap-across-their-straight-chord-refuses-at-interval-at-the-finest-eps.md`):
/// there the row asserts each pose `Embedded` or refused across a
/// straight chord ([`refused_across_a_straight_chord`]), and any other
/// refusal, one across the ellipse's arc among them, is red.
///
/// Red, a cylinder wall against a section face across an arc split to
/// the depth floor, if a station's distance from the ellipse is read
/// about its mean circle alone, which reads zero anywhere between its
/// semi-axes
/// (`work/embed/a-plane-face-on-a-conics-plane-keeps-a-run-of-one-rounding-from-the-conics-arcs.md`).
/// **The arc-held section's `Interval` loss, pinned**: at `Interval` at
/// the least ε the split of the seam corner's cylinder refuses its minted
/// section edge's witness at mid-span, whose residual encloses
/// `[0, 1.6199001374818595e-12]` against ε (its end pin encloses
/// `[0, 1.11e-12]`, under ε). That is sound, the truth is on the witness,
/// and the width is the arc-held parameter's
/// (`work/conic/an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval.md`,
/// whose witnesses these rows are: un-pin when it lands).
fn the_anchors_interval_loss(scalar: &str, refusal: &impl core::fmt::Debug) -> bool {
    let text = format!("{refusal:?}");
    scalar == "Interval"
        && tol().eps() == test_utils::least_eps()
        && text.contains("check: WitnessMidpoint")
        && text.contains(geom_brep::CertifyRead::WitnessAtMid.key())
        && text.contains("hi: 1.6199001374818595e-12")
}

#[test]
fn a_seam_corners_section_faces_are_embedded_beside_their_arcs_in_every_pose() {
    use topo::clearance::Embedding;
    use topo::splitting::SplitPart;
    fn row<T>(scalar: &str)
    where
        T: geom_core::Decide + geom_core::Bounds + geom_core::CertifiedBounds,
        T: topo::CertifiedPolicy + geom_core::Certifies,
        T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
    {
        let at = T::from_f64;
        let mut lost = 0;
        for (turn, z, t) in [(1.0f64, 2.5, 1.4f64), (FRAC_PI_2_OFF, 2.5, 1.4)] {
            let cylinder = topo::test_support::finished(
                "the turned cylinder",
                sweep::test_support::prism(
                    vec![
                        (Point2::new(at(turn.cos()), at(turn.sin())), at(1.0)),
                        (Point2::new(at(-turn.cos()), at(-turn.sin())), at(1.0)),
                    ],
                    at(2.5),
                    tol(),
                ),
                tol(),
            );
            let plane = topo::test_support::split_plane(
                Point3::new(at(turn.cos()), at(turn.sin()), at(z)),
                Vec3::new(at(t.sin()), at(0.0), at(t.cos())),
                tol(),
            );
            let halves = match split(&cylinder, &plane, tol()) {
                Ok(halves) => halves,
                Err(e) if the_anchors_interval_loss(scalar, &e) => {
                    lost += 1;
                    continue;
                }
                Err(e) => panic!("seams at {turn}, at {scalar}: splits: {e:?}"),
            };
            for (side, part) in [("below", halves.below), ("above", halves.above)] {
                let SplitPart::Body(half) = part else {
                    panic!("seams at {turn} {side}, at {scalar}: material on both sides");
                };
                let shape = half.clone().into_body();
                for (pose, report) in crate::band_open_mixed_chain::door_in_every_pose(half) {
                    // At `Interval` below `ε = 10⁻¹¹` a cap and the section
                    // face refuse across their straight chord, as on main.
                    let chord = scalar == "Interval"
                        && tol().eps() < 1e-11
                        && refused_across_a_straight_chord(&shape, &report.verdict);
                    assert!(
                        matches!(report.verdict, Embedding::Embedded) || chord,
                        "seams at {turn}, {side}, {pose}, at {scalar}: {:?} {:?}",
                        report.verdict,
                        report.receipt
                    );
                }
            }
        }
        assert_eq!(
            lost > 0,
            scalar == "Interval" && tol().eps() == test_utils::least_eps(),
            "at {scalar}, the anchor's Interval loss is pinned at the least ε alone: {lost} poses"
        );
    }
    row::<f64>("f64");
    row::<geom_core::Interval>("Interval");
}

/// A seam a twentieth of a radian past a quarter turn.
const FRAC_PI_2_OFF: f64 = core::f64::consts::FRAC_PI_2 + 0.05;

/// **A block through a seam corner's section face beside its arc reads
/// its crossing**, at both scalars: the halves of
/// [`a_seam_corners_section_faces_are_embedded_beside_their_arcs_in_every_pose`]
/// (seams at `1`), each with a block a tenth wide grafted in as a solid
/// of its own about `(0.713, 0.701, 1.5)`, a point of the section's
/// ellipse on an arc both the section face and a wall face hold. The
/// block passes through both faces beside that arc, and the door reads
/// `Crosses`: the crossing of the block's faces with the section face,
/// found by its own witness. It reads no lever beside the arc. Below
/// `ε = 10⁻¹¹` the walk refuses before the witness (on the pair budget,
/// or across the cap's straight chord,
/// `work/embed/a-section-face-against-a-cap-across-their-straight-chord-refuses-at-interval-at-the-finest-eps.md`),
/// which is read as never `Embedded`. Red if the crossing is missed, or
/// the half reads `Embedded`.
#[test]
fn a_block_through_a_seam_corners_section_face_beside_its_arc_reads_its_crossing() {
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};
    use topo::splitting::SplitPart;
    fn row<T>(scalar: &str)
    where
        T: geom_core::Decide + geom_core::Bounds + geom_core::CertifiedBounds,
        T: topo::CertifiedPolicy + geom_core::Certifies + geom_brep::ScalarLanes,
        T: topo::validate::ConstructionFacts,
        T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
    {
        let at = T::from_f64;
        let (turn, z, t) = (1.0f64, 2.5, 1.4f64);
        let cylinder = topo::test_support::finished(
            "the turned cylinder",
            sweep::test_support::prism(
                vec![
                    (Point2::new(at(turn.cos()), at(turn.sin())), at(1.0)),
                    (Point2::new(at(-turn.cos()), at(-turn.sin())), at(1.0)),
                ],
                at(2.5),
                tol(),
            ),
            tol(),
        );
        let plane = topo::test_support::split_plane(
            Point3::new(at(turn.cos()), at(turn.sin()), at(z)),
            Vec3::new(at(t.sin()), at(0.0), at(t.cos())),
            tol(),
        );
        let halves = match split(&cylinder, &plane, tol()) {
            Ok(halves) => halves,
            Err(e) if the_anchors_interval_loss(scalar, &e) => return,
            Err(e) => panic!("the cylinder splits, at {scalar}: {e:?}"),
        };
        assert!(
            !(scalar == "Interval" && tol().eps() == test_utils::least_eps()),
            "the anchor's Interval loss is pinned at the least ε and the split built"
        );
        // The wall's point at height 1.5 on the plane `x sin t + z cos t = d`.
        let d = turn.cos() * t.sin() + z * t.cos();
        let phi = ((d - 1.5 * t.cos()) / t.sin()).acos();
        let (cx, cy) = (phi.cos(), phi.sin());
        let block = sweep::test_support::brick::<T>(
            (cx - 0.05, cx + 0.05),
            (cy - 0.05, cy + 0.05),
            (1.45, 1.55),
            tol(),
        );
        for (side, part) in [("below", halves.below), ("above", halves.above)] {
            let SplitPart::Body(half) = part else {
                panic!("{side}, at {scalar}: material on both sides");
            };
            let mut body = half.into_body();
            topo::graft_disjoint(&mut body, &block).expect("the block grafts");
            let of = topo::geometric(&body, tol()).unwrap_or_else(|_| {
                topo::test_support::geometric_but_mergeable(&body, tol())
                    .expect("tier 3's local battery passes")
            });
            let report = topo::clearance::embedded(
                &of,
                body.faces().map(|(k, _)| k).collect(),
                geom_core::Band::linear(tol()).unwrap(),
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 1024,
                    max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
                },
            );
            // At the finest ε the walk refuses before it reaches the
            // crossing's witness: on the pair budget, or across the cap's
            // straight chord (the row the seam corner's row cites).
            let fine = tol().eps() < 1e-11 && matches!(report.verdict, Embedding::Refused(_));
            assert!(
                matches!(report.verdict, Embedding::Crosses(_)) || fine,
                "the block through the {side} half at {scalar} reads its crossing: {report:?}"
            );
        }
    }
    row::<f64>("f64");
    row::<geom_core::Interval>("Interval");
}

/// **Whether `verdict` refuses across a straight chord of `body`**: the
/// departure arm across an edge whose carrier is a line, or the depth
/// floor on two faces whose every shared edge is a line. The one refusal
/// the seam corner's and the brick's rows stand down on, at `Interval`
/// below `ε = 10⁻¹¹`
/// (`work/embed/a-section-face-against-a-cap-across-their-straight-chord-refuses-at-interval-at-the-finest-eps.md`);
/// a refusal across an ellipse's arc is not one.
pub(crate) fn refused_across_a_straight_chord<T: geom_core::Real>(
    body: &topo::Body<T>,
    verdict: &topo::clearance::Embedding,
) -> bool {
    use topo::clearance::{CellBudget, CertificateArm, Embedding, EngineRefusal, SharedCell};
    let line = |e| topo::query::edge_carrier_kind(body, e) == Some(geom::CurveKind::Line);
    match verdict {
        Embedding::Refused(EngineRefusal::Uncertified {
            shared: SharedCell::Edge(e),
            arm: CertificateArm::Departure,
            ..
        }) => line(*e),
        Embedding::Refused(EngineRefusal::Budget {
            stop: CellBudget::Depth { .. },
            a,
            b,
        }) => {
            let shared: Vec<_> = body
                .edges()
                .map(|(e, _)| e)
                .filter(|&e| {
                    let faces = topo::edge_faces(body, e);
                    faces.contains(a) && faces.contains(b)
                })
                .collect();
            !shared.is_empty() && shared.into_iter().all(line)
        }
        _ => false,
    }
}

/// **A cut at the edge two walls meet in takes that edge for its section.**
/// A half turn of a cylinder of height 1 with a cone to half its radius on
/// it, height 1 too: the two walls meet in a half circle in the plane
/// between them, and the section runs along it. The join copies the edge,
/// and mints no arc of its own for the section.
///
/// Red where an arc in the plane never stands in for the section.
#[test]
fn a_cut_at_the_edge_two_walls_meet_in_copies_it() {
    let p = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let half_turn = finished(
        "the half turn",
        sweep::test_support::revolved_about_y(
            vec![
                p(0.0, 0.0),
                p(1.0, 0.0),
                p(1.0, 1.0),
                p(0.5, 2.0),
                p(0.0, 2.0),
            ],
            sweep::Revolution::Partial(core::f64::consts::PI),
            tol(),
        ),
        tol(),
    );
    let pi = core::f64::consts::PI;
    // Half the cylinder, and half the frustum `π/3 · (1 + 1/2 + 1/4)`.
    let (below, above) = (pi / 2.0, pi / 6.0 * 1.75);
    for up in [1.0, -1.0] {
        let plane = topo::test_support::split_plane(
            Point3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, up, 0.0),
            tol(),
        );
        let r = split(&half_turn, &plane, tol()).unwrap();
        let want = if up > 0.0 {
            [above, below]
        } else {
            [below, above]
        };
        for (part, want) in [&r.above, &r.below].into_iter().zip(want) {
            let half = part.body().expect("both sides hold material");
            assert_eq!(validate_geometric(half, tol()), Ok(()), "{up:+}");
            let got = volume(half);
            assert!((got - want).abs() < 1e-9, "{up:+}: {got}, want {want}");
        }
        let arcs = half_turn
            .edges()
            .filter(|&(e, _)| {
                topo::query::edge_carrier_kind(&half_turn, e) == Some(geom::CurveKind::Circle)
            })
            .map(|(e, _)| e)
            .collect::<Vec<_>>();
        let copied = r.naming.edge_copies.rows();
        assert!(
            copied.iter().any(|(_, of)| arcs.contains(of)),
            "{up:+}: {copied:?} copies no arc"
        );
    }
}
