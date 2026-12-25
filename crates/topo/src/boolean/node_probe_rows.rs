//! **The node's de-risking probe**: the bodies the node is to produce,
//! built by hand through the Euler operators and handed to the at-rest
//! gate (tier 3), before any boolean builds them.
//!
//! Two unit cylinders whose axes meet at right angles, `A` about `z`,
//! `B` about `y`, cut each other in the two bisector-plane ellipses `e₁`
//! (`z = y`) and `e₂` (`z = −y`), which cross at the nodes `N± = ±x̂`.
//! Each ellipse is two arcs between the nodes, `hi` (`y > 0`) and `lo`
//! (`y < 0`).
//!
//! - The bicylinder `A ∩ B` is V2 E4 F4: four lunes, each bounded by one
//!   arc of each ellipse, alternating `A` and `B` round each node, which
//!   has valence 4.
//! - `A ∖ B` is two solids, the `z > 0` and `z < 0` pieces of `A`'s
//!   rod less the bicylinder, touching at both nodes, each with its own
//!   valence-2 vertex there. The top piece is built here, and both
//!   pieces as one body for the census lane's measurement.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use crate::Body;

use crate::construction::{FaceSurface, MefSite, MevSite};
use geom_brep::SurfacePair;
use geom_core::{Point3, Tol, Vec3};

use crate::node_lens::{arc, arcs, band, pair, top_piece};

/// **The bicylinder by hand**: `mvfs` at `N₊`, `mev` along `e₁`'s `hi`
/// arc to `N₋`, then three `mef`s closing `e₂`'s `lo` arc, `e₂`'s `hi`
/// arc and `e₁`'s `lo` arc, every face on `B` until the end, when each
/// lune takes the wall it lies on: `A` where its arcs are both `hi` or
/// both `lo`. `flip` mints the seed the other way round.
fn bicylinder(flip: bool) -> Body<f64> {
    let tol = Tol::witness();
    let (sa, sb, e1, e2) = pair();
    let mut body = Body::new();
    let (np, nm) = (Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0));
    let seed = body
        .mvfs(np, geom_brep::FaceSense::of_same_sense(!flip))
        .unwrap();
    let kb = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: sb,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let ka = body.add_surface(sa);
    let sp = SurfacePair::new(ka, kb);
    let on_b = || FaceSurface::Shared {
        key: kb,
        sense: geom_brep::FaceSense::ALONG,
    };
    let e1_hi = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            nm,
            arc(sp, &e1, (FRAC_PI_2, 3.0 * FRAC_PI_2)),
            tol,
        )
        .unwrap();
    let (vp, vm) = (seed.vertex, e1_hi.vertex);
    // e₂'s lo arc, N₋ → N₊.
    let lune = body
        .mef(
            MefSite::Chords {
                he1: e1_hi.he_minus,
                he2: e1_hi.he_plus,
            },
            arc(sp, &e2, (FRAC_PI_2, 3.0 * FRAC_PI_2)),
            on_b(),
            tol,
        )
        .unwrap();
    // e₂'s hi arc, N₊ → N₋, in one of the two lamina faces.
    let split = |body: &mut Body<f64>, face, from, to, spec| {
        let he1 = body.find_half_edge(face, from, to).expect("a half");
        let he2 = body.find_half_edge(face, to, from).expect("its partner");
        body.mef(MefSite::Chords { he1, he2 }, spec, on_b(), tol)
            .unwrap()
    };
    let host = if flip { lune.face } else { seed.face };
    let second = split(
        &mut body,
        host,
        vp,
        vm,
        arc(sp, &e2, (-FRAC_PI_2, FRAC_PI_2)),
    );
    // e₁'s lo arc, N₋ → N₊, splitting the face that holds both e₂ arcs.
    let both_e2 = [host, second.face]
        .into_iter()
        .find(|&f| {
            arcs(&body, f)
                .iter()
                .all(|(c, _)| format!("{c:?}") == format!("{e2:?}"))
        })
        .expect("a face bounded by e₂'s two arcs");
    split(
        &mut body,
        both_e2,
        vm,
        vp,
        arc(sp, &e1, (-FRAC_PI_2, FRAC_PI_2)),
    );
    // Each lune takes its wall.
    let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    for f in faces {
        let his: Vec<bool> = arcs(&body, f).iter().map(|(_, mid)| mid.y > 0.0).collect();
        if his.iter().all(|h| *h) || his.iter().all(|h| !*h) {
            body.set_face_surface(
                f,
                FaceSurface::Shared {
                    key: ka,
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        }
    }
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// **The bicylinder passes the at-rest gate**, V2 E4 F4, its volume
/// the closed form `16r³/3`. Minted the other way round it is the same
/// complex inside out, which the gate refuses at each of its four lunes:
/// each one's loops, read through the rotational lane, say the material
/// is on the side its bit does not; and the merge's reading of each pair
/// of lunes refuses where a point placed inside a lune stands off the
/// lune's own cover (its sense and its loop disagree).
#[test]
fn the_bicylinder_built_by_hand_is_a_finished_body() {
    let tol = Tol::witness();
    let done = crate::test_support::finished("the bicylinder", bicylinder(true), tol);
    let v =
        crate::mass_properties(&done, tol, crate::test_support::pinned_resolution(tol)).unwrap();
    assert!(
        (v.enclosure.volume - 16.0 / 3.0).abs() <= v.enclosure.volume_pad + 1e-12,
        "volume {} ± {}",
        v.enclosure.volume,
        v.enclosure.volume_pad
    );
    let c = crate::readback::euler_counts(&done);
    assert_eq!((c.v, c.e, c.f), (2, 4, 4));
    let errs = crate::finish(crate::Built::of(bicylinder(false)), tol).expect_err("inside out");
    let inverted: std::collections::BTreeSet<_> = errs
        .iter()
        .map(|e| match e {
            crate::ValidationError::CurvedSenseInverted { face } => Ok(*face),
            crate::ValidationError::MergeUndecidedAtRest { refusal, .. } => match &**refusal {
                crate::merge_faces::MergeCoplanarError::PairInsideDisagrees { face, .. } => {
                    Ok(*face)
                }
                other => Err(format!("{other:?}")),
            },
            other => Err(format!("{other:?}")),
        })
        .collect::<Result<_, _>>()
        .unwrap_or_else(|e| panic!("inside out, every refusal names a lune: {e}"));
    assert_eq!(inverted.len(), 4, "inside out, each lune refused: {errs:?}");
}

/// **The top piece of `A ∖ B` passes the at-rest gate**, its volume
/// `A`'s rod above `z = 0` (`2π`) less the bicylinder's upper half
/// (`8/3`). Its rim runs about `−z`, against the ellipses' winding, so
/// the wall face's loop closes on `A`'s chart.
#[test]
fn a_piece_of_the_subtraction_built_by_hand_is_a_finished_body() {
    let tol = Tol::witness();
    let done = crate::test_support::finished(
        "the top piece",
        top_piece(false, Vec3::new(0.0, 0.0, -1.0)),
        tol,
    );
    let v =
        crate::mass_properties(&done, tol, crate::test_support::pinned_resolution(tol)).unwrap();
    let want = 2.0 * PI - 8.0 / 3.0;
    assert!(
        (v.enclosure.volume - want).abs() <= v.enclosure.volume_pad + 1e-12,
        "volume {} ± {}, want {want}",
        v.enclosure.volume,
        v.enclosure.volume_pad
    );
}

/// **Both pieces of `A ∖ B` as one body**, the bottom the top turned a
/// half-turn about `x`: two solids touching at the two nodes. Each
/// piece is finished on its own (above); what the gate says of the
/// pair is the census's reading of their touch, measured here.
#[test]
#[ignore = "a measurement for the census lane: cargo nextest run -p topo --run-ignored only -E 'test(/both_pieces/)' --no-capture"]
fn both_pieces_of_the_subtraction_as_one_body() {
    let tol = Tol::witness();
    let top = top_piece(false, Vec3::new(0.0, 0.0, -1.0));
    let half_turn = geom_core::test_support::rigid(
        &geom_core::Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI),
        tol,
    );
    let bottom = crate::transform_rigid(&top, &half_turn).unwrap();
    let mut both = top;
    crate::graft_disjoint(&mut both, &bottom).unwrap();
    let census = crate::census::census_and_certify(
        &both,
        &crate::ContactRecords::default(),
        band(),
        tol,
        None,
    );
    eprintln!("PROBE both pieces, census: {census:?}");
    eprintln!(
        "PROBE both pieces, gate: {:?}",
        crate::finish(crate::Built::of(both), tol).map(|_| "finished")
    );
}

/// **Two lunes of the bicylinder are two carriers by a point inside a
/// face.** Each lune's whole boundary, two half-ellipses, lies on both
/// cylinders, so no point the boundary places stands off the other
/// carrier and the boundary's claims leave the pair in band. The point
/// of the first lune's carrier the placement door decides inside it
/// ([`crate::face_reach::face_region_inside`]) stands past the band from the
/// other cylinder, and the door answers two carriers there, at a point
/// that is no boundary point.
#[test]
fn two_lunes_are_two_carriers_by_a_point_inside_a_face() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let done = crate::test_support::finished("the bicylinder", bicylinder(true), tol);
    let faces: Vec<_> = done.faces().map(|(f, _)| f).collect();
    let mut read = 0;
    for (i, &fa) in faces.iter().enumerate() {
        for &fb in &faces[i + 1..] {
            let (sa, sb) = (
                done.proven_face(fa).record().surface,
                done.proven_face(fb).record().surface,
            );
            if sa == sb {
                continue;
            }
            let verdict = crate::boolean::carrier_pair_decided(&done, fa, &done, fb, band);
            let Ok(Ok(crate::boolean::PairVerdict::Two(two))) = &verdict else {
                panic!("two lunes on two cylinders are two carriers: {verdict:?}")
            };
            let at = two.point().point();
            let boundary: Vec<_> = [fa, fb]
                .iter()
                .flat_map(|&f| {
                    let region = crate::face_reach::face_region(&done, f, band).unwrap();
                    region.known().iter().map(|k| k.point()).collect::<Vec<_>>()
                })
                .collect();
            assert!(
                boundary.iter().all(|p| (*p - at).norm() > 1e-6),
                "the point that decides it is inside a face, no boundary point: {at:?}"
            );
            read += 1;
        }
    }
    assert_eq!(
        read, 4,
        "each lune meets the two lunes of the other cylinder"
    );
}

/// A lune's known points inside it are its window's middle and the
/// steps across its edges that the carrier's foot brings back onto the
/// cylinder: more than one lands on each lune, and a point moved off the
/// carrier is placed off it and never minted.
#[test]
fn a_lune_knows_points_inside_it_on_its_carrier_and_none_off_it() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let done = crate::test_support::finished("the bicylinder", bicylinder(true), tol);
    for (f, _) in done.faces() {
        let inside = crate::face_reach::inside_points_of(&done, f, band);
        assert!(
            inside.len() >= 2,
            "the middle and a step across an edge land inside lune {f:?}: {}",
            inside.len()
        );
        for &(q, how) in &inside {
            assert_ne!(how, geom_brep::Placed::PlaneTrim, "a lune is curved");
            // By a reader of the row's own: a point of the bicylinder
            // (A ∩ B, A about z and B about y) lies within both, and on
            // the wall of one.
            let (ra, rb) = (q.x.hypot(q.y), q.x.hypot(q.z));
            assert!(ra <= 1.0 + 1e-9 && rb <= 1.0 + 1e-9, "{q:?}: {ra} {rb}");
            assert!(
                (ra - 1.0).abs() < 1e-9 || (rb - 1.0).abs() < 1e-9,
                "on a wall: {q:?}"
            );
            for d in [1e-3, 0.1, 0.5] {
                let off = Point3::new(q.x * (1.0 + d), q.y * (1.0 + d), q.z * (1.0 + d));
                assert!(
                    crate::face_reach::mints_inside(&done, f, off, band).is_none(),
                    "{off:?} is off lune {f:?}'s carrier, so no point is known there"
                );
            }
        }
    }
}

/// A step across a sphere cap's rim leaves the sphere, so only its foot
/// on the sphere can be placed inside the cap: the step in from each of
/// its two rim edges is known inside it, and the steps out past the rim
/// are not. The third point is its middle: the cap's loop winds round the
/// sphere's axis, and its chart window is its latitudes, from the rim to
/// the pole it holds.
#[test]
fn a_sphere_cap_knows_a_step_in_from_each_rim_edge_put_on_the_sphere() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let (body, cap) = crate::test_support_fixtures::sphere_cap(0.5, tol);
    let inside = crate::face_reach::inside_points_of(&body, cap, band);
    assert_eq!(
        inside.len(),
        3,
        "the middle, and the step in from each rim edge, put on the sphere"
    );
    for &(q, how) in &inside {
        assert!(q.z < 0.5, "inside the cap is below its rim: {q:?}");
        // By a reader of the row's own: on the unit sphere.
        assert!(
            ((q - Point3::origin()).norm() - 1.0).abs() < 1e-9,
            "on the sphere: {q:?}"
        );
        assert_ne!(how, geom_brep::Placed::PlaneTrim, "a cap is curved");
    }
}

// Every point minted inside a face lies in it, checked by a membership
// test of the row's own, not the placement door.

/// The band the inside rows read at.
fn inside_band() -> geom_core::Band {
    geom_core::Band::linear(Tol::witness()).unwrap()
}

/// Ray-casting point-in-polygon, the row's own reader.
fn in_polygon(poly: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut inside = false;
    for i in 0..poly.len() {
        let (x1, y1) = poly[i];
        let (x2, y2) = poly[(i + 1) % poly.len()];
        if (y1 > y) != (y2 > y) && x < (x2 - x1) * (y - y1) / (y2 - y1) + x1 {
            inside = !inside;
        }
    }
    inside
}

/// The prism over `profile`'s top: every point minted inside it is on
/// its plane and inside the profile, by [`in_polygon`]; at least one is.
fn top_inside_lies_in_it(profile: &[(f64, f64)]) {
    let tol = Tol::witness();
    let body = crate::test_support_fixtures::prism::<f64>(profile, 1.0, tol).body;
    let body = crate::test_support::finished("prism", body, tol);
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    let inside = crate::face_reach::inside_points_of(&body, top, inside_band());
    assert!(!inside.is_empty(), "a point is known inside {profile:?}");
    for &(q, _) in &inside {
        assert!((q.z - 1.0).abs() < 1e-12, "{q:?}");
        assert!(
            in_polygon(profile, q.x, q.y),
            "minted outside the face: {q:?}"
        );
    }
}

/// **A point minted inside a plane face that is not convex lies in it.**
/// An L, whose window's middle is its reflex vertex; a U, whose window's
/// middle is in the notch; a comb, whose steps across edges land across
/// a narrow gap.
#[test]
fn points_inside_plane_faces_that_are_not_convex_lie_in_them() {
    top_inside_lies_in_it(&[
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ]);
    top_inside_lies_in_it(&[
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (2.0, 3.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ]);
    top_inside_lies_in_it(&[
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 2.0),
        (3.0, 2.0),
        (3.0, 0.05),
        (2.95, 0.05),
        (2.95, 2.0),
        (0.0, 2.0),
    ]);
}

/// **A point minted inside a holed top lies on the top and not in its
/// hole.**
#[test]
fn points_inside_a_holed_top_avoid_the_hole() {
    let tol = Tol::witness();
    let body = crate::test_support_fixtures::holed_block::<f64>(3.0, &[1.5], tol);
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    let inside = crate::face_reach::inside_points_of(&body, top, inside_band());
    assert!(!inside.is_empty(), "a point is known inside the holed top");
    for &(q, _) in &inside {
        assert!((q.z - 2.0).abs() < 1e-12, "{q:?}");
        assert!(
            (0.0..=3.0).contains(&q.x) && (0.0..=2.0).contains(&q.y),
            "{q:?}"
        );
        assert!(
            !((1.0..=2.0).contains(&q.x) && (0.5..=1.5).contains(&q.y)),
            "minted in the hole: {q:?}"
        );
    }
}

/// **A point minted inside a cylinder wall lies on it, across the seam
/// too.** Walls over `u ∈ (−0.3, 0.3)` (across the seam), `(0.2, 6.0)`
/// (almost a turn) and `(−3, 3)`, each sheet sided by its loop: every
/// point is on the unit cylinder, inside the wall's height and inside its
/// span of `u`, read by the row's own angle.
#[test]
fn points_inside_a_wall_across_the_seam_lie_in_it() {
    let tol = Tol::witness();
    for (u0, u1) in [(-0.3, 0.3), (0.2, 6.0), (-3.0, 3.0)] {
        let mut a = crate::Body::<f64>::new();
        let fa = crate::test_support_fixtures::cyl_wall_sheet(
            &mut a,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (u0, u1),
            (-0.5, 0.5),
            tol,
        );
        crate::test_support_fixtures::set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol);
        let inside = crate::face_reach::inside_points_of(&a, fa, inside_band());
        assert!(
            !inside.is_empty(),
            "a point is known inside the wall over ({u0}, {u1})"
        );
        for &(q, _) in &inside {
            let mut u = q.y.atan2(q.x);
            if u < u0 - 1e-12 {
                u += core::f64::consts::TAU;
            }
            assert!((q.x.hypot(q.y) - 1.0).abs() < 1e-9, "{q:?}");
            assert!((-0.5..=0.5).contains(&q.z), "{q:?}");
            assert!(
                u >= u0 - 1e-12 && u <= u1 + 1e-12,
                "minted off the wall: {q:?} at u {u}"
            );
        }
    }
}
