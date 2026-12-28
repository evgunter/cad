//! **The wedge-end doors that need a curved body** (D1 tier 3): the
//! split's and the boolean's refusals where a tangency would leave a
//! material crescent, their counter-rows, and the consumers of a cusp
//! body. A cusp or slit is legal at rest iff its tangency is
//! jet-determinate; a tangency is constructed (the profile's cusp
//! joint) or decided Zero where an op meets it. The refusals here are
//! arms not yet built: the two coincident cusp edges a material
//! crescent owes along its line
//! (`work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md`).
//!
//! The split and boolean doors are `topo`'s; their rows live here
//! because they need a real curved body, which `sweep` builds. The
//! profile's doors are pinned in `profile`'s own suites
//! (`declared_tangency.rs`, `path_property.rs`, `rejections.rs`).
//!
//! The consumer rows at the end hold a cusp body the profile's
//! `.cusp()` door builds to the other half of the clause: a consumer
//! answers, or refuses typed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use sweep::ExtrudeSide;
use sweep::blend::{BlendError, chamfer_edges, fillet_edges};
use sweep::test_support::{brick, finished, sketch_at};
use sweep::{Extruded, Extrusion, extrude};
use topo::construction::Construct;
use topo::{Body, BooleanErrorKind, ContactMark, EdgeKey, KnifeEdgeSite, ShellError};

fn tol() -> Tol {
    Tol::witness()
}

/// A full circle as two semicircular arcs, vertices at `(cx ± r, cy)`.
fn circle(cx: f64, cy: f64, r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(cx + r, cy), 1.0),
        (Point2::new(cx - r, cy), 1.0),
    ])
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(x0, y0), 0.0),
        (Point2::new(x1, y0), 0.0),
        (Point2::new(x1, y1), 0.0),
        (Point2::new(x0, y1), 0.0),
    ])
}

/// `loops` on the xy plane at height `z0`, extruded `h` along `+z`.
fn extruded(loops: Vec<ProfileLoop<f64>>, z0: f64, h: f64) -> Extruded<f64> {
    let profile = Profile::new(sketch_at(z0), loops)
        .validate(tol())
        .expect("the fixture's profile validates");
    extrude(
        &profile,
        Extrusion::Distance {
            depth: h,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .expect("the fixture extrudes")
}

/// The 6 × 6 × 1 plate with a unit round hole on the z axis; the
/// hole's two arcs meet at `(±1, 0)`, so the plane `x = 1` is tangent
/// to the hole wall along the vertical line through a vertex.
fn plate_with_hole() -> Body<f64> {
    extruded(
        vec![rect(-3.0, -3.0, 3.0, 3.0), circle(0.0, 0.0, 1.0)],
        0.0,
        1.0,
    )
    .body
    .into_body()
}

/// The DECLARED cusp ([`sweep::test_support::lune`]).
fn lune() -> ProfileLoop<f64> {
    sweep::test_support::lune(tol())
}

/// The edges check 4 marks `Tangent`, each by its two endpoints.
fn tangent_edges(body: &Body<f64>) -> Vec<(EdgeKey, [Point3<f64>; 2])> {
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    topo::contact_marks(body, tol())
        .expect("the body is tier-3 valid")
        .iter()
        .filter(|(_, m)| **m == ContactMark::Tangent)
        .map(|(e, _)| {
            let (v0, v1) = body.edge_vertices(e).unwrap();
            let ends = [point(v0), point(v1)];
            (e, ends)
        })
        .collect()
}

fn on_the_kiss(p: &Point3<f64>) -> bool {
    p.x.abs() < 1e-9 && p.y.abs() < 1e-9
}

// ---------------------------------------------------------------------
// The split: a cut that would leave a material crescent refuses.
// ---------------------------------------------------------------------

/// **A split plane tangent to a hole wall refuses at the split.** On
/// the hole's side of `x = 1` the material near the tangent line is two
/// crescents between the cut face and the wall, each vanishing to a
/// knife edge (a doubled cusp), which owes two coincident cusp edges
/// the split does not build yet. The reduction reads the graze and
/// refuses it there. Both orientations of the plane, since the side
/// that carries the crescents is `below` in one and `above` in the
/// other.
#[test]
fn a_split_tangent_to_a_hole_wall_refuses_the_knife_edge_it_would_mint() {
    let body = plate_with_hole();
    let body = sweep::test_support::finished("the body", body, tol());
    for normal in [1.0, -1.0] {
        let plane = topo::test_support::split_plane(
            Point3::new(1.0, 0.0, 0.0),
            Vec3::new(normal, 0.0, 0.0),
            geom_core::Tol::witness(),
        );
        let knife = match topo::split(&body, &plane, tol()) {
            Err(e) => *e
                .knife_edge()
                .unwrap_or_else(|| panic!("normal {normal}: refused {e:?}, not the knife edge")),
            Ok(_) => panic!("normal {normal}: answered"),
        };
        let wall = body.face_surface(knife.wall);
        assert_eq!(
            wall.map(geom::Surface::kind),
            Ok(geom::SurfaceKind::Cylinder),
            "normal {normal}: the hole's wall"
        );
        let KnifeEdgeSite::Edge(seam) = knife.at else {
            panic!("normal {normal}: read along the seam, got {:?}", knife.at);
        };
        let (v0, v1) = body.edge_vertices(seam).unwrap();
        for v in [v0, v1] {
            let q = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            assert!(
                (q.x - 1.0).abs() < 1e-12 && q.y.abs() < 1e-12,
                "normal {normal}: the seam at (1, 0), {q:?}"
            );
        }
    }
}

/// The door's two counter-rows. A plane cutting THROUGH the hole meets
/// its wall transversally and cuts clean; a cut across a DECLARED cusp
/// (the lune's strut, at mid-height) cuts clean and keeps the cusp,
/// which is inherited, not minted.
#[test]
fn a_split_through_the_hole_or_across_a_declared_cusp_still_cuts() {
    let through = topo::test_support::split_plane(
        Point3::new(0.5, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        geom_core::Tol::witness(),
    );
    let halves = topo::split(
        &sweep::test_support::finished("the operand", plate_with_hole(), tol()),
        &through,
        tol(),
    )
    .expect("a transverse cut");
    for (side, part) in [("above", &halves.above), ("below", &halves.below)] {
        let body = part.body().expect("material on both sides of x = 0.5");
        assert_eq!(
            topo::validate_geometric(body, tol()),
            Ok(()),
            "{side} is tier-3 valid"
        );
        assert!(
            tangent_edges(body).is_empty(),
            "{side}: no tangent edge on a transverse cut"
        );
    }

    let cusp = extruded(vec![lune()], 0.0, 1.0);
    let operand = sweep::test_support::finished("the fixture", cusp.body.clone(), tol());
    let mid = topo::test_support::split_plane(
        Point3::new(0.0, 0.0, 0.5),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Tol::witness(),
    );
    let halves = topo::split(&operand, &mid, tol()).expect("a cut across the strut");
    for (side, part) in [("above", &halves.above), ("below", &halves.below)] {
        let body = part.body().expect("material on both sides of z = 0.5");
        let tangent = tangent_edges(body);
        assert_eq!(tangent.len(), 1, "{side}: the strut's half, {tangent:?}");
        assert!(
            tangent[0].1.iter().all(on_the_kiss),
            "{side}: the tangent edge is the declared strut, {tangent:?}"
        );
    }
}

/// **A π seam at the cut is not a wedge end, and cuts.** The rounded
/// shoulder: a quarter arc centred at the origin runs from the corner
/// `(0,1)` down to `(-1,0)`, so `y = 1` is tangent to its wall along
/// the vertex ruling — the hole-wall row's shape exactly — but here the
/// wall's material and the section's lie on the SAME side (aligned
/// normals): the piece below meets the cut in a smooth seam. Only the
/// material pairing tells the two apart, and this row fails a door
/// that decides by surface kind.
#[test]
fn a_split_tangent_to_a_rounded_shoulder_cuts_at_a_seam() {
    let body = shoulder(1.0);
    let on_the_ruling = |p: &Point3<f64>| p.x.abs() < 1e-9 && (p.y - 1.0).abs() < 1e-9;
    let halves = topo::split(&body, &shoulder_cut(), tol())
        .unwrap_or_else(|e| panic!("a seam at the cut must cut, got {e:?}"));
    let mut seams = 0;
    for (side, part) in [("above", &halves.above), ("below", &halves.below)] {
        let piece = part
            .body()
            .unwrap_or_else(|| panic!("material {side} y = 1"));
        assert_eq!(
            topo::validate_geometric(piece, tol()),
            Ok(()),
            "{side} is tier-3 valid"
        );
        for (edge, ends) in tangent_edges(piece) {
            assert!(
                ends.iter().all(on_the_ruling),
                "{side}: a tangent edge off the ruling, {ends:?}"
            );
            // The section plane against a cylinder is jet-determinate
            // (κ_rel = 1/r), so the must-carry rule demands the
            // intrinsic description over the seam's CURRENT pair.
            let e = piece.get_edge(edge).unwrap();
            let face_surface = |he| {
                let face = piece.face_of_half_edge(he).unwrap();
                piece.get_face(face).unwrap().surface
            };
            let faces =
                geom_brep::SurfacePair::new(face_surface(e.he_plus), face_surface(e.he_minus));
            let description = piece
                .get_curve_geom(e.curve)
                .and_then(|g| g.certified())
                .expect("the seam is described")
                .description();
            let geom_brep::EdgeDescription::TangentIntersection { pair, .. } = *description else {
                panic!("{side}: the seam stores {description:?}, not its intrinsic tangency");
            };
            assert_eq!(
                pair, faces,
                "{side}: the seam's tangency names its two faces"
            );
            seams += 1;
        }
    }
    assert_eq!(seams, 1, "the one seam the cut mints");
}

/// The rounded shoulder of [`a_split_tangent_to_a_rounded_shoulder_cuts_at_a_seam`],
/// extruded `h` along `+z`: the unit quarter arc from `(0,1)` down to
/// `(-1,0)` below the 2 × 2 block, `2 + π/4` of section below `y = 1`
/// and `2` above.
fn shoulder(h: f64) -> topo::AtRestBody<f64> {
    let bulge = (std::f64::consts::PI / 8.0).tan();
    let outline = bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 0.0),
        (Point2::new(2.0, 0.0), 0.0),
        (Point2::new(2.0, 2.0), 0.0),
        (Point2::new(0.0, 2.0), 0.0),
        (Point2::new(0.0, 1.0), bulge),
    ]);
    finished("the shoulder", extruded(vec![outline], 0.0, h).body, tol())
}

/// `y = 1`, tangent to the shoulder's wall along its vertex ruling,
/// normal `−y`. Normal `+y` refuses earlier, at the reduction
/// (`ConsecutiveOnSectors`), for a reason of its own:
/// `work/cleavetail/split-shoulder-refuses-one-orientation-at-the-reduction.md`.
fn shoulder_cut() -> topo::SplitPlane<f64> {
    topo::test_support::split_plane(Point3::new(0.0, 1.0, 0.0), Vec3::new(0.0, -1.0, 0.0), tol())
}

/// **The tangent ruling stores what the must-carry rule demands, at
/// every depth.** The shoulder's seam is a ruling of the unit cylinder
/// against its tangent plane, `κ_rel = 1`, and the rule levers the
/// sagitta at the faces' extent (`topo::wedge_reach`): the wall's
/// quarter arc and the section's width reach past the radius, so the
/// arm is the radius and the sagitta `1/2` at every depth. Every depth
/// stores the intrinsic tangency, both pieces tier-3 valid with their
/// closed-form volumes; the depths are the ones that put a sagitta
/// levered at the ruling's own length under, in and over the band
/// (multiples of `√(2ε)`, 2% either side of each boundary).
#[test]
fn a_split_tangent_to_a_thin_shoulder_describes_its_ruling_by_the_rule() {
    let eps = tol().eps();
    let k = tol().k();
    let unit = (2.0 * eps).sqrt();
    let root_k = k.sqrt();
    for c in [
        0.25,
        0.5,
        0.8,
        0.99,
        1.01,
        1.5,
        2.5,
        0.99 * root_k,
        1.01 * root_k,
        4.0,
        8.0,
    ] {
        let h = c * unit;
        let label = format!("h = {c}·√(2ε) = {h:e}");
        let result = topo::split(&shoulder(h), &shoulder_cut(), tol());
        let halves = result.unwrap_or_else(|e| panic!("{label}: the shoulder cuts, got {e:?}"));
        let want = [("above", 2.0 + std::f64::consts::FRAC_PI_4), ("below", 2.0)];
        let mut seams = 0;
        for ((side, area), part) in want.into_iter().zip([&halves.above, &halves.below]) {
            let piece = part
                .body()
                .unwrap_or_else(|| panic!("{label}: material {side}"));
            assert_eq!(
                topo::validate_geometric(piece, tol()),
                Ok(()),
                "{label}: {side} is tier-3 valid"
            );
            let volume =
                topo::test_support::pinned_volume("the measured body", piece, tol()).volume;
            assert!(
                (volume - area * h).abs() <= 1e-9 * area * h,
                "{label}: {side} holds {volume:e}, want {:e}",
                area * h
            );
            let point = |v| *piece.get_point(piece.get_vertex(v).unwrap().point).unwrap();
            let surface_of = |he| {
                let face = piece.face_of_half_edge(he).unwrap();
                piece.get_face(face).unwrap().surface
            };
            let on_the_ruling = |p: Point3<f64>| p.x.abs() <= eps && (p.y - 1.0).abs() <= eps;
            // The seam: the ruling's edge between the wall and the cut.
            for (ek, e) in piece.edges() {
                let (start, end) = piece.edge_vertices(ek).unwrap();
                let pair = [surface_of(e.he_plus), surface_of(e.he_minus)];
                let kinds = pair.map(|s| piece.get_surface(s).unwrap().kind());
                if !(on_the_ruling(point(start)) && on_the_ruling(point(end)))
                    || !kinds.contains(&geom::SurfaceKind::Cylinder)
                {
                    continue;
                }
                let description = piece
                    .get_curve_geom(e.curve)
                    .and_then(|g| g.certified())
                    .expect("the seam is described")
                    .description();
                assert!(
                    matches!(
                        description,
                        geom_brep::EdgeDescription::TangentIntersection { pair: named, .. }
                            if *named == geom_brep::SurfacePair::new(pair[0], pair[1])
                    ),
                    "{label}: {side}'s seam is the wall's and the section's tangency, got \
                     {description:?}"
                );
                seams += 1;
            }
        }
        assert_eq!(seams, 1, "{label}: the one seam the cut mints");
    }
}

/// **A cut across a tangent seam describes each piece by the rule over
/// the piece.** The `y < 1` piece of the shoulder cut at its seam (the
/// unit cylinder's ruling `x = 0, y = 1`, `κ_rel = 1`, stored as the
/// intrinsic tangency) is cut again by `z = 1 − d` (both normals) and
/// `z = d`, so the seam splits into a long piece and one of length `d`.
/// The rule levers each piece's sagitta at its faces' extent
/// (`topo::wedge_reach`), and the short piece's wall and section still
/// run the shoulder's width, past the radius: both pieces keep the
/// intrinsic tangency, tier-3 valid with their closed-form volumes, at
/// the lengths that put a sagitta levered at the piece's own length
/// under, in and over the band (multiples of `√(2ε)`, 1% either side
/// of each boundary).
#[test]
fn a_cut_across_a_tangent_seam_describes_each_piece_by_the_rule() {
    let eps = tol().eps();
    let k = tol().k();
    let unit = (2.0 * eps).sqrt();
    let root_k = k.sqrt();
    let area = 2.0 + std::f64::consts::FRAC_PI_4;
    let topo::SplitPart::Body(wall) = topo::split(&shoulder(1.0), &shoulder_cut(), tol())
        .expect("the shoulder cuts at its seam")
        .above
    else {
        panic!("material on the wall's side of the seam")
    };
    let wall = wall;
    for c in [
        0.25,
        0.5,
        0.99,
        1.01,
        1.5,
        0.99 * root_k,
        1.01 * root_k,
        4.0,
        8.0,
    ] {
        let d = c * unit;
        for (z, up) in [(1.0 - d, 1.0), (1.0 - d, -1.0), (d, 1.0), (d, -1.0)] {
            let label = format!("d = {c}·√(2ε) = {d:e}, z = {z}, normal {up}·z");
            let plane = topo::test_support::split_plane(
                Point3::new(0.0, 0.0, z),
                Vec3::new(0.0, 0.0, up),
                tol(),
            );
            let result = topo::split(&wall, &plane, tol());
            let halves = result.unwrap_or_else(|e| panic!("{label}: the seam cuts, got {e:?}"));
            // The plane's normal side holds `z > cut` for `+z`.
            let heights = if up > 0.0 { [1.0 - z, z] } else { [z, 1.0 - z] };
            for (height, part) in heights.into_iter().zip([&halves.above, &halves.below]) {
                let piece = part
                    .body()
                    .unwrap_or_else(|| panic!("{label}: both sides hold material"));
                assert_eq!(
                    topo::validate_geometric(piece, tol()),
                    Ok(()),
                    "{label}: the {height:e} piece is tier-3 valid"
                );
                let volume =
                    topo::test_support::pinned_volume("the measured body", piece, tol()).volume;
                assert!(
                    (volume - area * height).abs() <= 1e-9 * area * height,
                    "{label}: the {height:e} piece holds {volume:e}, want {:e}",
                    area * height
                );
                let point = |v| *piece.get_point(piece.get_vertex(v).unwrap().point).unwrap();
                let surface_of = |he| {
                    let face = piece.face_of_half_edge(he).unwrap();
                    piece.get_face(face).unwrap().surface
                };
                let on_the_ruling = |p: Point3<f64>| p.x.abs() <= eps && (p.y - 1.0).abs() <= eps;
                let seams: Vec<_> = piece
                    .edges()
                    .filter(|(ek, e)| {
                        let (start, end) = piece.edge_vertices(*ek).unwrap();
                        on_the_ruling(point(start))
                            && on_the_ruling(point(end))
                            && [e.he_plus, e.he_minus].into_iter().any(|he| {
                                piece.get_surface(surface_of(he)).unwrap().kind()
                                    == geom::SurfaceKind::Cylinder
                            })
                    })
                    .map(|(_, e)| e.clone())
                    .collect();
                let [seam] = &seams[..] else {
                    panic!(
                        "{label}: the {height:e} piece has one seam, got {}",
                        seams.len()
                    )
                };
                let curve = piece
                    .get_curve_geom(seam.curve)
                    .and_then(|g| g.certified())
                    .expect("the seam is described");
                let faces = [surface_of(seam.he_plus), surface_of(seam.he_minus)];
                assert!(
                    matches!(
                        curve.description(),
                        geom_brep::EdgeDescription::TangentIntersection { pair, .. }
                            if *pair == geom_brep::SurfacePair::new(faces[0], faces[1])
                    ),
                    "{label}: the {height:e} piece keeps the tangency of its faces, got {:?}",
                    curve.description()
                );
            }
        }
    }
}

/// The shoulder seam a piece holds: its description's arm, and the kinds
/// of the surfaces it names, in sorted order.
fn shoulder_seam(piece: &Body<f64>) -> (&'static str, Vec<geom::SurfaceKind>) {
    let eps = tol().eps();
    let on_the_ruling = |p: Point3<f64>| p.x.abs() <= eps && (p.y - 1.0).abs() <= eps;
    let point = |v| *piece.get_point(piece.get_vertex(v).unwrap().point).unwrap();
    let kind = |s| piece.get_surface(s).unwrap().kind();
    let seams: Vec<_> = piece
        .edges()
        .filter(|(ek, _)| {
            let (start, end) = piece.edge_vertices(*ek).unwrap();
            on_the_ruling(point(start)) && on_the_ruling(point(end))
        })
        .collect();
    let [(_, seam)] = seams[..] else {
        panic!("one seam on the ruling, got {}", seams.len())
    };
    let curve = piece
        .get_curve_geom(seam.curve)
        .and_then(|g| g.certified())
        .expect("the seam is described");
    let (arm, mut kinds) = match curve.description() {
        geom_brep::EdgeDescription::OnPair { pair } => ("OnPair", pair.keys().map(kind).to_vec()),
        geom_brep::EdgeDescription::Chart(chart) => ("Chart", vec![kind(chart.surface)]),
        geom_brep::EdgeDescription::Intersection { pair, .. } => {
            ("Intersection", pair.keys().map(kind).to_vec())
        }
        geom_brep::EdgeDescription::TangentIntersection { pair, .. } => {
            ("TangentIntersection", pair.keys().map(kind).to_vec())
        }
        geom_brep::EdgeDescription::Scaffold(_) => ("Scaffold", Vec::new()),
    };
    kinds.sort_by_key(|k| format!("{k:?}"));
    (arm, kinds)
}

/// **One locus, one description, whichever door made it.** The thin
/// shoulder's seam the chord mints (a cut at depth `h = ½√(2ε)`) and
/// the short piece `split_edge` leaves of the deep shoulder's tangent
/// seam (a cut at `z = d`, `d = ½√(2ε)`) are the same geometric locus —
/// a short ruling of the unit cylinder against its tangent plane,
/// between faces that run past the radius — and both store it as the
/// tangency of those two surfaces.
#[test]
fn the_shoulder_seam_stores_one_description_through_the_chord_and_split_edge() {
    let short = 0.5 * (2.0 * tol().eps()).sqrt();
    let chord = topo::split(&shoulder(short), &shoulder_cut(), tol())
        .expect("the thin shoulder cuts at its seam");
    let topo::SplitPart::Body(wall) = topo::split(&shoulder(1.0), &shoulder_cut(), tol())
        .expect("the shoulder cuts at its seam")
        .above
    else {
        panic!("material on the wall's side of the seam")
    };
    let wall = wall;
    let plane =
        topo::test_support::split_plane(Point3::new(0.0, 0.0, short), Vec3::unit_z(), tol());
    let pieces = topo::split(&wall, &plane, tol()).expect("the seam cuts short");
    let by_split_edge = pieces.below.body().expect("the short piece");
    let want = (
        "TangentIntersection",
        vec![geom::SurfaceKind::Cylinder, geom::SurfaceKind::Plane],
    );
    assert_eq!(
        shoulder_seam(chord.above.body().expect("material above")),
        want,
        "the chord's seam is the tangency"
    );
    assert_eq!(
        shoulder_seam(by_split_edge),
        want,
        "split_edge's short piece is the same tangency"
    );
}

/// The cap of `piece` lying in `z = height`, read within ε: the thin
/// shoulder's two caps are only `½√(2ε)` apart.
fn cap_at(piece: &Body<f64>, height: f64) -> topo::FaceKey {
    let caps: Vec<_> = piece
        .faces()
        .filter(|(fk, _)| {
            matches!(
                piece.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if frame.axis().z.abs() > 0.5 && (frame.origin().z - height).abs() < tol().eps()
            )
        })
        .map(|(k, _)| k)
        .collect();
    let [cap] = caps[..] else {
        panic!("one cap at z = {height}, got {}", caps.len())
    };
    cap
}

/// **An offset that lengthens the seam keeps the tangency.** The thin
/// shoulder's chord seam (`h = ½√(2ε)`) is the intrinsic tangency, its
/// wedge levered at the faces' extent; it is re-anchored when either
/// cap moves out by `d = c·√(2ε)`, the seam then `h + d` long, and the
/// body is valid at rest with the seam still the tangency.
#[test]
fn an_offset_cap_re_asks_the_shoulder_pair_over_its_new_length() {
    let h = 0.5 * (2.0 * tol().eps()).sqrt();
    let wall = topo::split(&shoulder(h), &shoulder_cut(), tol())
        .expect("the thin shoulder cuts at its seam")
        .above
        .body()
        .expect("material on the wall's side")
        .clone();
    assert_eq!(
        shoulder_seam(&wall).0,
        "TangentIntersection",
        "the short seam is the tangency"
    );
    // Lengthened to `(½ + c)·√(2ε)`, past the band's `√K` at K = 10 at
    // every ε row (an absolute `d` of a millimetre is in band at 1e-6).
    for height in [0.0, h] {
        for d in [4.0, 16.0].map(|c| c * (2.0 * tol().eps()).sqrt()) {
            let label = format!("the cap at z = {height:e} moved out by {d:e}");
            let mut body = topo::Body::clone(&wall);
            topo::replace_faces_offset(
                &mut body,
                &[cap_at(&wall, height)],
                d,
                tol(),
                geom_core::WorkAllowance::ONE,
            )
            .unwrap_or_else(|e| panic!("{label}: the offset builds, got {e:?}"));
            assert_eq!(
                topo::test_support::validate_completed(&body, tol()),
                Ok(()),
                "{label}: the body is valid at rest"
            );
            assert_eq!(
                shoulder_seam(&body),
                (
                    "TangentIntersection",
                    vec![geom::SurfaceKind::Cylinder, geom::SurfaceKind::Plane]
                ),
                "{label}: the lengthened seam is the determinate tangency"
            );
        }
    }
}

/// **A join of the seam's pieces keeps the tangency.** The wall piece
/// of a shoulder `7·√(2ε)` deep carries its seam as the intrinsic
/// tangency; `split_edge` cuts two pieces `d = c·√(2ε)` long off its
/// start, each still the tangency (its faces run past the radius, the
/// wedge's arm), and the join takes the seam back to one tangency,
/// valid at rest.
#[test]
fn a_join_of_the_seams_pieces_keeps_the_tangency() {
    let unit = (2.0 * tol().eps()).sqrt();
    let ruling = |piece: &Body<f64>| -> Vec<EdgeKey> {
        let eps = tol().eps();
        let on = |p: Point3<f64>| p.x.abs() <= eps && (p.y - 1.0).abs() <= eps;
        let point = |v| *piece.get_point(piece.get_vertex(v).unwrap().point).unwrap();
        piece
            .edges()
            .filter(|&(k, _)| {
                let (start, end) = piece.edge_vertices(k).unwrap();
                on(point(start)) && on(point(end))
            })
            .map(|(k, _)| k)
            .collect()
    };
    let description = |piece: &Body<f64>, e: EdgeKey| {
        let curve = piece.get_edge(e).unwrap().curve;
        let c = piece.get_curve_geom(curve).unwrap().certified().unwrap();
        (format!("{:?}", c.description()), c.params())
    };
    for c in [0.4, 0.9] {
        let d = c * unit;
        let label = format!("d = {c}·√(2ε)");
        let mut body = topo::split(&shoulder(7.0 * unit), &shoulder_cut(), tol())
            .expect("the shoulder cuts at its seam")
            .above
            .body()
            .expect("material on the wall's side")
            .clone()
            .into_body();
        let [seam] = ruling(&body)[..] else {
            panic!("{label}: one seam")
        };
        let cut = |body: &mut Body<f64>, e: EdgeKey, len: f64| {
            let (_, (t0, t1)) = description(body, e);
            body.split_edge(e, t0 + (t1 - t0) * (d / len), tol())
                .unwrap_or_else(|err| panic!("{label}: the seam splits, got {err:?}"))
                .new_edge
        };
        let rest = cut(&mut body, seam, 7.0 * unit);
        cut(&mut body, rest, 7.0 * unit - d);
        let tangent = |body: &Body<f64>| {
            ruling(body)
                .into_iter()
                .map(|e| description(body, e).0.starts_with("TangentIntersection"))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            tangent(&body),
            [true; 3],
            "{label}: every piece is the tangency"
        );
        let band = geom_core::Band::linear(tol()).unwrap();
        body.join_edges(band, tol())
            .unwrap_or_else(|e| panic!("{label}: the pieces join, got {e:?}"));
        assert_eq!(
            topo::validate_geometric(&body, tol()),
            Ok(()),
            "{label}: valid at rest"
        );
        assert_eq!(tangent(&body), [true], "{label}: one tangency seam");
    }
}

/// **A cut turned about the tangent ruling refuses before the chord's
/// first-order reading.** The section table reads the turned plane
/// tangent while the wall's sag off it stays in the zero band, and the
/// must-carry rule's first order would meter the turn over the ruling;
/// at every turn the rule could leave in band or read a corner, the
/// reduction refuses first, so neither
/// [`topo::JoinError::TangentChordEscalated`] nor
/// [`topo::JoinError::TangentChordRefuted`] is reached, and a cut
/// that answers is tier-3 valid.
#[test]
fn a_cut_turned_about_the_ruling_refuses_before_the_chord() {
    let eps = tol().eps();
    for h in [1.0, 0.5 * (2.0 * eps).sqrt()] {
        let body = shoulder(h);
        for theta in [
            1e-10_f64, 1e-9, 3e-9, 1e-8, 3e-8, 1e-7, 1e-6, 1e-5, 4e-5, 1e-4,
        ] {
            let label = format!("h = {h:e}, θ = {theta:e}");
            let normal = Vec3::new(theta.sin(), -theta.cos(), 0.0);
            let plane = topo::test_support::split_plane(Point3::new(0.0, 1.0, 0.0), normal, tol());
            match topo::split(&body, &plane, tol()) {
                Ok(halves) => {
                    for part in [&halves.above, &halves.below] {
                        if let Some(piece) = part.body() {
                            assert_eq!(
                                topo::validate_geometric(piece, tol()),
                                Ok(()),
                                "{label}: a side that answers is tier-3 valid"
                            );
                        }
                    }
                }
                Err(topo::SplitError::Join(
                    e @ (topo::JoinError::TangentChordEscalated { .. }
                    | topo::JoinError::TangentChordRefuted { .. }),
                )) => panic!("{label}: the chord's first-order arm is reached: {e:?}"),
                Err(_) => {}
            }
        }
    }
}

// ---------------------------------------------------------------------
// The boolean: a tangent operand pair refuses at the op.
// ---------------------------------------------------------------------

/// **The internal kiss the curved boolean could turn into a wedge end
/// refuses typed at the op** (the crescent a subtract would leave): the
/// crescent is material, which owes two coincident cusp edges no arm
/// builds (`work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md`),
/// and the carry refuses the walls' face–face record on the divided
/// wall.
#[test]
fn a_boolean_that_would_kiss_a_curved_face_refuses_typed_at_the_op() {
    let disc = |what: &str, c: ProfileLoop<f64>, z0: f64, z1: f64| {
        finished(what, extruded(vec![c], z0, z1).body, tol())
    };
    let big = disc("the big disc", circle(0.0, 2.0, 2.0), 0.0, 1.0);
    let small = disc("the small disc", circle(0.0, 1.0, 1.0), -1.0, 3.0);
    match topo::subtract(&big, &small, tol()) {
        Err(e) => assert_eq!(
            e.kind(),
            BooleanErrorKind::CarryRefused,
            "internal kiss, subtract: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
        Ok(r) => panic!("internal kiss, subtract: expected a refusal, got a result {r:?}"),
    }
}

/// **A plane cutter tangent to a hole wall answers every op.** The
/// cutter's face `x = 1` touches the unit hole of a 6 × 6 × 1 plate
/// along the ruling `x = 1, y = 0`, their outward normals agreeing
/// there: the glue door glues the pair `Tangent`, claiming nothing of
/// the materials, and each op's result is tier-3 valid at its closed
/// form, but the plate less the cutter's. That leaves the ruling in the
/// cut face, the hole's wall tangent to it on both sides: the material
/// parts it into two coincident edges, each bounding a cusp (D1's
/// doubled cusp), whose reading on a line of coincident edges is not
/// built, and it refuses `EdgeInFace` (`Tangent`) rather than build the
/// one edge the face passes through.
#[test]
fn a_plane_tangent_to_a_hole_answers_every_op() {
    let plate = finished("the holed plate", plate_with_hole(), tol());
    let cutter = finished(
        "the cutter",
        brick::<f64>((1.0, 4.0), (-4.0, 4.0), (-1.0, 2.0), tol()),
        tol(),
    );
    let pi = std::f64::consts::PI;
    match topo::subtract(&plate, &cutter, tol()) {
        Err(topo::BooleanError::EdgeInFace {
            gap: topo::EdgeInFaceGap::Tangent,
            ..
        }) => {}
        other => panic!("plate ∖ cutter: want EdgeInFace (Tangent), got {other:?}"),
    }
    for (name, got, want) in [
        (
            "cutter ∖ plate",
            topo::subtract(&cutter, &plate, tol()),
            60.0,
        ),
        (
            "plate ∪ cutter",
            topo::union(&plate, &cutter, tol()),
            96.0 - pi,
        ),
        (
            "plate ∩ cutter",
            topo::intersect(&plate, &cutter, tol()),
            12.0,
        ),
    ] {
        let body = match got {
            Ok(topo::BooleanResult::Body(b)) => b.body,
            other => panic!("{name}: want a body, got {other:?}"),
        };
        let v = topo::test_support::pinned_volume("the measured body", &body, tol()).volume;
        assert!((v - want).abs() < 1e-9, "{name}: volume {v}, want {want}");
        assert_eq!(
            topo::validate_geometric(&body, tol()),
            Ok(()),
            "{name}: tier 3"
        );
        // The wall touches the hole at one vertex, tangent: read at
        // second order under the plane of the tie's ray and parting. In
        // ∪ the cutter's wall meets the plate's top there along two
        // collinear shared lines: its clips read them as one side, which
        // the top's carrier signs, though the top is read by nothing at
        // that vertex.
        crate::band_open_mixed_chain::embedded_in_every_pose(name, finished(name, body, tol()));
    }
}

/// **The plate and its tangent cutter's union is embedded off the
/// dyadic grid and at both scalars**: the fixture of
/// [`a_plane_tangent_to_a_hole_answers_every_op`] scaled by `0.7` and
/// shifted by `(0.13, 1/3)`, and as built, at `f64` and at `Interval`,
/// each asked in the program's poses. The cutter's wall meets the plate's
/// top along two collinear shared lines through the hole's tangent
/// vertex, read by its clips as one side; red if that vertex is typed
/// stuck again.
#[test]
fn a_plane_tangent_to_a_holes_union_is_embedded_off_the_grid_at_both_scalars() {
    fn row<T>(scalar: &str)
    where
        T: geom_core::Decide
            + geom_core::Bounds
            + geom_core::CertifiedBounds
            + topo::CertifiedPolicy
            + geom_core::Certifies,
        T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
    {
        for (grid, k, (sx, sy)) in [
            ("on the grid", 1.0, (0.0, 0.0)),
            ("off the grid", 0.7, (0.13, 1.0 / 3.0)),
        ] {
            let at = |x: f64, y: f64| Point2::new(T::from_f64(k * x + sx), T::from_f64(k * y + sy));
            let flat = T::from_f64(0.0);
            let round = T::from_f64(1.0);
            let plate = sweep::test_support::extruded(
                sketch_at(T::zero()),
                vec![
                    bulge_loop(vec![
                        (at(-3.0, -3.0), flat),
                        (at(3.0, -3.0), flat),
                        (at(3.0, 3.0), flat),
                        (at(-3.0, 3.0), flat),
                    ]),
                    bulge_loop(vec![(at(1.0, 0.0), round), (at(-1.0, 0.0), round)]),
                ],
                T::from_f64(k),
                tol(),
            );
            let cutter = brick::<T>(
                (k + sx, 4.0 * k + sx),
                (-4.0 * k + sy, 4.0 * k + sy),
                (-k, 2.0 * k),
                tol(),
            );
            let what = format!("plate ∪ cutter, {grid}, at {scalar}");
            let body = match topo::union(
                &finished("the holed plate", plate, tol()),
                &finished("the cutter", cutter, tol()),
                tol(),
            ) {
                Ok(topo::BooleanResult::Body(b)) => b.body,
                other => panic!("{what}: want a body, got {other:?}"),
            };
            crate::band_open_mixed_chain::embedded_in_every_pose(
                &what,
                finished(&what, body, tol()),
            );
        }
    }
    row::<f64>("f64");
    row::<geom_core::Interval>("Interval");
}

/// **The tangent cutter's union is embedded whichever side, hole and
/// tilt**: the plate and its cutter of
/// [`a_plane_tangent_to_a_hole_answers_every_op`] with the cutter on the
/// hole's `-x` side, a smaller hole tangent at `(1, 0.3)`, and one off
/// the grid tangent at `x = 0.7`, each united and asked as built, turned
/// a quarter about `z`, `0.3` about `x`, `2.1` about `y`, `1.3` about a
/// generic axis, and `1e-15` about the tangent ruling; then the cutter
/// tilted about that ruling by `1e-16`, `2.2e-16` and `1e-12`, united
/// and asked as built. At `1e-9` the union refuses `Escalated`. The tangent vertex
/// holds a wall's two collinear shared lines against a top read by
/// nothing there; red if any body reads other than `Embedded`.
#[test]
fn a_plane_tangent_to_a_holes_union_is_embedded_whichever_side_hole_and_tilt() {
    use geom_core::Affine3;
    use topo::FinishedBody;
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};
    let rigid = |m: Affine3<f64>| geom_core::test_support::rigid(&m, tol());
    let embedded = |what: &str, b: &topo::AtRestBody<f64>| {
        let r = topo::clearance::embedded(
            &b.geometric(),
            b.faces().map(|(f, _)| f).collect(),
            geom_core::Band::linear(tol()).expect("a band"),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
                max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
            },
        );
        assert!(
            matches!(r.verdict, Embedding::Embedded),
            "{what}: {:?} {:?}",
            r.verdict,
            r.receipt
        );
    };
    let union = |what: &str, plate: Body<f64>, cutter: topo::AtRestBody<f64>| match topo::union(
        &finished("the plate", plate, tol()),
        &cutter,
        tol(),
    ) {
        Ok(topo::BooleanResult::Body(b)) => finished(what, b.body, tol()),
        other => panic!("{what}: want a body, got {other:?}"),
    };
    let cutter = |xs| {
        finished(
            "the cutter",
            brick::<f64>(xs, (-4.0, 4.0), (-1.0, 2.0), tol()),
            tol(),
        )
    };
    let plate_at = |loops| extruded(loops, 0.0, 1.0).body.into_body();
    let y = Vec3::new(0.0, 1.0, 0.0);
    for (name, plate, xs) in [
        ("the cutter on the -x side", plate_with_hole(), (-4.0, -1.0)),
        (
            "a small hole tangent at (1, 0.3)",
            plate_at(vec![rect(-3.0, -3.0, 3.0, 3.0), circle(0.5, 0.3, 0.5)]),
            (1.0, 4.0),
        ),
        (
            "a hole off the grid tangent at x = 0.7",
            plate_at(vec![rect(-3.0, -3.0, 3.0, 3.0), circle(0.1, 0.2, 0.6)]),
            (0.7, 4.0),
        ),
    ] {
        let u = union(name, plate, cutter(xs));
        for (pose, m) in [
            ("as built", Affine3::identity()),
            (
                "a quarter about z",
                Affine3::rotation_about_axis(
                    Point3::origin(),
                    Vec3::new(0.0, 0.0, 1.0),
                    core::f64::consts::FRAC_PI_2,
                ),
            ),
            (
                "0.3 about x",
                Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), 0.3),
            ),
            (
                "2.1 about y",
                Affine3::rotation_about_axis(Point3::origin(), y, 2.1),
            ),
            (
                "1.3 about a generic axis",
                Affine3::rotation_about_axis(
                    Point3::new(0.3, 0.1, -0.7),
                    Vec3::new(3.0, -2.0, 6.0) * (1.0 / 7.0),
                    1.3,
                ),
            ),
            (
                "1e-15 about the ruling",
                Affine3::rotation_about_axis(Point3::new(1.0, 0.0, 1.0), y, 1e-15),
            ),
        ] {
            let what = format!("{name}, {pose}");
            let moved = u
                .moved(&rigid(m), tol())
                .unwrap_or_else(|e| panic!("{what}: the move: {e:?}"));
            embedded(&what, &moved);
        }
    }
    let tilted = |angle: f64| {
        cutter((1.0, 4.0))
            .moved(
                &rigid(Affine3::rotation_about_axis(
                    Point3::new(1.0, 0.0, 1.0),
                    y,
                    angle,
                )),
                tol(),
            )
            .unwrap_or_else(|e| panic!("the cutter tilted {angle}: the move: {e:?}"))
    };
    for angle in [1e-16, 2.2e-16, 1e-12] {
        let what = format!("the cutter tilted {angle} about the ruling");
        embedded(&what, &union(&what, plate_with_hole(), tilted(angle)));
    }
    // Tilted 1e-9 the wall leaves the hole's ruling at an angle the band
    // escalates, and the union refuses typed before any walk.
    let got = topo::union(
        &finished("the plate", plate_with_hole(), tol()),
        &tilted(1e-9),
        tol(),
    );
    assert!(
        matches!(got, Err(topo::BooleanError::Escalated { .. })),
        "the cutter tilted 1e-9: want Escalated, got {got:?}"
    );
}

/// **Two discs kissing externally touch at every op**: unit discs about
/// `(0, 0)` and `(2, 0)`, extruded over `z ∈ [0, 1]`, meet along the
/// ruling `x = 1, y = 0` only. No edge of the result has a wedge end:
/// each disc keeps its own edge on the ruling, ∪ is the two solids with
/// the edge–edge record of those two edges, ∖ returns each disc, and ∩
/// is empty.
#[test]
fn two_discs_kissing_externally_touch_at_every_op() {
    let disc = |what: &str, cx: f64| {
        finished(
            what,
            extruded(vec![circle(cx, 0.0, 1.0)], 0.0, 1.0).body,
            tol(),
        )
    };
    crate::common::touch_union::assert_touch_at_every_op(
        "the external kiss",
        &disc("the left disc", 0.0),
        &disc("the right disc", 2.0),
        [Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0)],
        [Point3::new(0.0, 0.0, 0.5), Point3::new(2.0, 0.0, 0.5)],
    );
}

// ---------------------------------------------------------------------
// The consumers: a cusp body refuses typed or comes out sane.
// ---------------------------------------------------------------------

/// **The chamfer refuses the cusp strut typed, and the fillet builds
/// it** — on the lune's cusp (wedge 0) and on a lune-shaped hole's slit
/// (wedge 2π) alike. The supports meet tangentially: the chamfer's arms
/// are plane–plane and a cylinder meeting a plane in a circle, so the
/// kiss meets its refusal for a pair its arms do not cover
/// (`ChamferArmUnsupported`), and the fillet's ball
/// rests in the
/// crescent away from the edge, which builds tier-3 valid
/// (`a_knife_edge_fillet_builds_where_its_ball_is_defined` checks its
/// volume against the closed form).
#[test]
fn the_chamfer_refuses_a_cusp_or_slit_strut_typed_and_the_fillet_builds_it() {
    let cusp = extruded(vec![lune()], 0.0, 1.0);
    let slit = extruded(vec![rect(-1.0, -1.0, 3.0, 5.0), lune()], 0.0, 1.0);
    for (name, built, loop_index) in [("cusp", &cusp, 0), ("slit", &slit, 1)] {
        let strut = built.strut_edges()[loop_index]
            .iter()
            .flatten()
            .copied()
            .find(|&e| tangent_edges(&built.body).iter().any(|(t, _)| *t == e))
            .expect("the strut the cusp joint swept is marked Tangent");
        let operand = sweep::test_support::at_rest(&built.body, tol());
        let refusal = chamfer_edges(&operand, &[strut], 0.05, tol())
            .err()
            .unwrap_or_else(|| panic!("{name}: chamfered a wedge-{name} edge"));
        assert!(
            matches!(
                refusal.error,
                BlendError::ChamferArmUnsupported { meet: sweep::blend::Meet::Edge(edge), .. } if edge == strut
            ),
            "{name}: expected the chamfer's arm refusal on the strut, got {refusal:?}"
        );
        let out = fillet_edges(&operand, &[strut], 0.05, tol())
            .unwrap_or_else(|r| panic!("{name}: the fillet refused {:?}", r.error));
        topo::validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{name}: the fillet is tier-3 valid, got {e:?}"));
    }
}

/// **Shell refuses a cusp or slit body typed.** Neither refusal is a
/// wedge-specific door — an inward offset of the cusp's walls has no
/// place to meet near the kiss, and the slit's two unequal cylinders
/// have no closed-form pose — but both are typed at the op, at a thin
/// wall and a thick one, and no body ships.
#[test]
fn shell_refuses_a_cusp_or_slit_body_typed() {
    let cusp = extruded(vec![lune()], 0.0, 1.0);
    let slit = extruded(vec![rect(-1.0, -1.0, 3.0, 5.0), lune()], 0.0, 1.0);
    for (name, body) in [("cusp", &cusp.body), ("slit", &slit.body)] {
        for thickness in [1e-3, 0.05] {
            match topo::shell(
                &finished("the operand", body.clone(), tol()),
                thickness,
                tol(),
                geom_core::WorkAllowance::ONE,
            ) {
                Err(ShellError::Face { .. }) => {}
                Err(other) => panic!(
                    "{name} at {thickness}: an unexpected refusal {other_at}",
                    other_at = other.render(geom_brep::recourse::Reading::Build)
                ),
                Ok(_) => panic!("{name} at {thickness}: shelled a wedge-{name} body"),
            }
        }
    }
}

/// The lune's cusp and the lune-shaped hole's slit, each with the
/// strut its cusp joint swept.
fn cusp_and_slit() -> [(&'static str, Extruded<f64>, EdgeKey); 2] {
    let cusp = extruded(vec![lune()], 0.0, 1.0);
    let slit = extruded(vec![rect(-1.0, -1.0, 3.0, 5.0), lune()], 0.0, 1.0);
    [("cusp", cusp, 0), ("slit", slit, 1)].map(|(name, built, loop_index)| {
        let strut = built.strut_edges()[loop_index]
            .iter()
            .flatten()
            .copied()
            .find(|&e| tangent_edges(&built.body).iter().any(|(t, _)| *t == e))
            .expect("the strut the cusp joint swept is marked Tangent");
        (name, built, strut)
    })
}

/// **Offsetting a wall at the cusp refuses typed at the strut.** Either
/// wall moved by ±0.05 meets its held partner in a tangency, not a curve
/// an edge can carry, and the section door names the strut.
#[test]
fn offsetting_a_cusp_wall_refuses_the_tangent_section_at_the_strut() {
    for (name, built, strut) in cusp_and_slit() {
        let edge = built.body.get_edge(strut).unwrap();
        let face_of = |he| {
            let l = built.body.get_half_edge(he).unwrap().parent_loop;
            built.body.get_loop(l).unwrap().face
        };
        for face in [face_of(edge.he_plus), face_of(edge.he_minus)] {
            for d in [0.05, -0.05] {
                let mut body: topo::Body<f64> = (*built.body).clone();
                match topo::replace_faces_offset(
                    &mut body,
                    &[face],
                    d,
                    tol(),
                    geom_core::WorkAllowance::ONE,
                ) {
                    Err(topo::ReplaceFaceError::EdgeSection {
                        edge,
                        verdict: topo::SectionVerdict::Tangent,
                        ..
                    }) => assert_eq!(edge, strut, "{name} {face:?} by {d}: the strut"),
                    other => {
                        panic!("{name} {face:?} by {d}: want EdgeSection (Tangent), got {other:?}")
                    }
                }
            }
        }
    }
}

/// **A cusp body meshes and measures.** The lune is 3π/2 and the plate
/// round its lune-shaped hole 24 − 3π/2; both tessellate to a mesh
/// `check_mesh` passes.
#[test]
fn a_cusp_body_meshes_and_measures_its_closed_form() {
    let lune_area = 1.5 * std::f64::consts::PI;
    for ((name, built, _), want) in cusp_and_slit()
        .into_iter()
        .zip([lune_area, 24.0 - lune_area])
    {
        let body = finished("the cusp body", built.body, tol());
        let v = topo::test_support::pinned_volume("the cusp body", &body, tol()).volume;
        assert!((v - want).abs() < 1e-9, "{name}: volume {v}, want {want}");
        let m = mesh::tessellate(&body, 5e-3, tol()).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        mesh::validate::check_mesh(&m).unwrap_or_else(|e| panic!("{name}: mesh {e:?}"));
    }
}

/// **A box over the cusp line answers every op.** The box
/// `[−½, ½]² × [¼, ¾]` straddles the strut at mid-height. Each op is
/// tier-3 valid, and the volumes close: ∪ + ∩ and ∖ + ∩ against the
/// operands, and the cusp's and the slit's ∩ against the box, since the
/// two bodies split the box between them. ∪ and ∖ keep the strut above
/// and below the box, two `Tangent` edges on the kiss line; ∩ keeps the
/// piece inside it, one.
#[test]
fn a_box_over_the_cusp_line_answers_every_op() {
    let volume =
        |what, b: &topo::AtRestBody<f64>| topo::test_support::pinned_volume(what, b, tol()).volume;
    let boxed = finished(
        "the box",
        sweep::test_support::brick::<f64>((-0.5, 0.5), (-0.5, 0.5), (0.25, 0.75), tol()),
        tol(),
    );
    let vb = volume("the box", &boxed);
    let mut caps = 0.0;
    for (name, built, _) in cusp_and_slit() {
        let a = finished("the cusp body", built.body, tol());
        let va = volume("the cusp body", &a);
        let mut got = [0.0; 3];
        for (i, (op, r, struts)) in [
            ("∪", topo::union(&a, &boxed, tol()), 2),
            ("∖", topo::subtract(&a, &boxed, tol()), 2),
            ("∩", topo::intersect(&a, &boxed, tol()), 1),
        ]
        .into_iter()
        .enumerate()
        {
            let body = match r {
                Ok(topo::BooleanResult::Body(b)) => b.body,
                other => panic!("{name} {op}: want a body, got {other:?}"),
            };
            assert_eq!(
                topo::validate_geometric(&body, tol()),
                Ok(()),
                "{name} {op}: tier 3"
            );
            // The cusp strut is read at second order.
            crate::band_open_mixed_chain::embedded_in_every_pose(
                &format!("{name} {op}"),
                finished("the result", body.clone(), tol()),
            );
            let on_line = tangent_edges(&body)
                .iter()
                .filter(|(_, ends)| ends.iter().all(on_the_kiss))
                .count();
            assert_eq!(
                on_line, struts,
                "{name} {op}: Tangent edges on the kiss line"
            );
            got[i] = volume("the result", &body);
        }
        let [vu, vd, vi] = got;
        assert!(vi > 0.0, "{name}: the box meets the body, ∩ = {vi}");
        assert!(
            (vu + vi - (va + vb)).abs() < 1e-9,
            "{name}: ∪ + ∩ = {} vs {}",
            vu + vi,
            va + vb
        );
        assert!(
            (vd + vi - va).abs() < 1e-9,
            "{name}: ∖ + ∩ = {} vs {va}",
            vd + vi
        );
        caps += vi;
    }
    assert!(
        (caps - vb).abs() < 1e-9,
        "the two ∩ fill the box: {caps} vs {vb}"
    );
}

/// **A nested aligned touch answers every op**: a unit disc about
/// `(1, 0)` inside a radius-2 disc about the origin, both over
/// `z ∈ [0, 1]`, their walls tangent along the ruling `x = 2, y = 0`
/// with their outward normals agreeing there. The glue door glues the
/// walls `Tangent`, claiming nothing of the materials, the lump reads
/// the thin wall `In`, and the union, the intersection and `thin ∖ fat`
/// are tier-3 valid at their closed forms.
///
/// **`fat ∖ thin` refuses at its finish.** The body the difference
/// builds is wrong:
/// `work/tang/a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material`.
/// Its crescents beside the line are material, so the line owes two
/// coincident cusp edges, and the build keeps each wall's own π seam
/// instead. The thin wall's faces then run through the material wedge
/// of the fat wall's edge. The at-rest gate does not certify that body.
/// It refuses with exactly one embedding finding,
/// `Uncertified { SecondOrder }` at the fat wall's seam edge `3v1`, on
/// the fat wall's face `3v1` against the thin wall's `8v3`. The thin
/// wall's seam on the line is its own edge, tied to the fat wall's by
/// the op's record, and the two faces leave the tied line on one side
/// with opposed normals: a cusp across a tie (`topo::injective`'s
/// `one_side_across_a_tie`). Red where that difference finishes (the
/// wrong body passes), refuses another way, or spends the pair budget
/// first, as it did while the cusp was read on a common edge only
/// (`work/embedgate/the-nested-kiss-pair-spends-the-pair-budget-where-it-refused-second-order-at-once`).
#[test]
fn a_nested_aligned_touch_answers_every_op() {
    let disc =
        |what: &str, c: ProfileLoop<f64>| finished(what, extruded(vec![c], 0.0, 1.0).body, tol());
    let fat = disc("the fat disc", circle(0.0, 0.0, 2.0));
    let thin = disc("the thin disc", circle(1.0, 0.0, 1.0));
    let pi = std::f64::consts::PI;
    for (name, got, want) in [
        (
            "fat ∪ thin",
            topo::union(&fat, &thin, tol()),
            Some(4.0 * pi),
        ),
        ("thin ∖ fat", topo::subtract(&thin, &fat, tol()), None),
        ("fat ∩ thin", topo::intersect(&fat, &thin, tol()), Some(pi)),
    ] {
        match (got, want) {
            (Ok(topo::BooleanResult::Body(b)), Some(want)) => {
                let v =
                    topo::test_support::pinned_volume("the measured body", &b.body, tol()).volume;
                assert!((v - want).abs() < 1e-9, "{name}: volume {v}, want {want}");
                assert_eq!(
                    topo::validate_geometric(&b.body, tol()),
                    Ok(()),
                    "{name}: tier 3"
                );
            }
            (Ok(topo::BooleanResult::Empty), None) => {}
            (other, want) => panic!("{name}: want {want:?}, got {other:?}"),
        }
    }
    match topo::subtract(&fat, &thin, tol()) {
        Err(topo::BooleanError::ResultInvalid { findings }) => match findings.as_slice() {
            [topo::ValidationError::EmbeddingUncertified { refusal, .. }] => {
                let topo::clearance::EngineRefusal::Uncertified {
                    a,
                    b,
                    shared: topo::clearance::SharedCell::Edge(edge),
                    arm: topo::clearance::CertificateArm::SecondOrder,
                } = refusal
                else {
                    panic!("fat ∖ thin: refused SecondOrder at an edge, got {refusal:?}");
                };
                assert_eq!(
                    format!("{edge:?}"),
                    "EdgeKey(3v1)",
                    "fat ∖ thin: at the fat wall's seam edge on the line"
                );
                let pair = [*a, *b];
                let mut keys = pair.map(|f| format!("{f:?}"));
                keys.sort();
                assert_eq!(
                    keys,
                    ["FaceKey(3v1)", "FaceKey(8v3)"],
                    "fat ∖ thin: refused on the fat wall's face against the thin wall's: {refusal:?}"
                );
            }
            other => panic!("fat ∖ thin: one embedding refusal, got {other:?}"),
        },
        other => panic!(
            "fat ∖ thin: the wrong body refuses at its finish, got {:?}",
            other.map(|r| r.body().map(|b| topo::test_support::pinned_volume(
                "the measured body",
                &b.body,
                tol()
            )
            .volume))
        ),
    }
}

/// **A thin shoulder's seam is clean at its build ε.** The wall piece
/// of a shoulder `c·√(2ε)` deep (`c ≤ 1`, where a sagitta levered at the
/// ruling's own length would be zero-side) stores its seam as the
/// tangency of faces that run past the radius, and tier 3 reads the
/// body at the ε it was built at.
#[test]
fn a_thin_shoulders_seam_is_clean_at_its_build_eps() {
    let eps = tol().eps();
    for c in [0.25, 0.5, 0.8] {
        let wall = topo::split(&shoulder(c * (2.0 * eps).sqrt()), &shoulder_cut(), tol())
            .expect("the thin shoulder cuts at its seam")
            .above
            .body()
            .expect("material on the wall's side")
            .clone()
            .into_body();
        assert_eq!(
            shoulder_seam(&wall).0,
            "TangentIntersection",
            "c = {c}: the seam is the tangency"
        );
        assert_eq!(
            topo::validate_geometric(&wall, tol()),
            Ok(()),
            "c = {c}: clean at the ε it was built at"
        );
    }
}

/// The shoulder seam a piece holds, by key ([`shoulder_seam`]'s edge).
fn shoulder_seam_edge(piece: &Body<f64>) -> EdgeKey {
    let eps = tol().eps();
    let on_the_ruling = |p: Point3<f64>| p.x.abs() <= eps && (p.y - 1.0).abs() <= eps;
    let point = |v| *piece.get_point(piece.get_vertex(v).unwrap().point).unwrap();
    let seams: Vec<_> = piece
        .edges()
        .filter(|(ek, _)| {
            let (start, end) = piece.edge_vertices(*ek).unwrap();
            on_the_ruling(point(start)) && on_the_ruling(point(end))
        })
        .map(|(k, _)| k)
        .collect();
    let [seam] = seams[..] else {
        panic!("one seam on the ruling, got {}", seams.len())
    };
    seam
}

/// **A conventional form stated over a determinate tangency is a
/// defect** (the third review's witness). The shoulder `3√K·√(2ε)` deep
/// stores its seam as the intrinsic tangency; restated by hand as the
/// pair, or as a derived image in the plane's chart
/// (`Body::set_edge_curve`, which certifies incidence alone), tier 3
/// reads the rule determinate and refuses `TangentNotIntrinsic`: the
/// check keys on the description's form.
#[test]
fn a_conventional_form_stated_over_a_determinate_tangency_is_a_defect() {
    let depth = 3.0 * tol().k().sqrt() * (2.0 * tol().eps()).sqrt();
    let wall = topo::split(&shoulder(depth), &shoulder_cut(), tol())
        .expect("the shoulder cuts at its seam")
        .above
        .body()
        .expect("material on the wall's side")
        .clone();
    assert_eq!(shoulder_seam(&wall).0, "TangentIntersection");
    let seam = shoulder_seam_edge(&wall);
    let curve = wall
        .get_curve_geom(wall.get_edge(seam).unwrap().curve)
        .and_then(topo::CurveGeom::certified)
        .unwrap()
        .clone();
    let pair = curve
        .description()
        .pair()
        .expect("the tangency names its pair");
    let plane = pair
        .keys()
        .into_iter()
        .find(|&k| matches!(wall.get_surface(k), Ok(geom::Surface::Plane { .. })))
        .expect("the cut's plane is one side of the seam");
    assert!(!curve.authority().is_declared(), "the seam is derived");
    for (form, spec) in [
        ("OnPair", curve.restated_on_pair(pair)),
        ("Chart", curve.restated_in_chart(plane)),
    ] {
        let mut restated = topo::Body::clone(&wall);
        restated
            .set_edge_curve(seam, spec, tol())
            .unwrap_or_else(|e| panic!("{form}: the restatement certifies by incidence: {e:?}"));
        assert_eq!(
            topo::validate_geometric(&restated, tol()),
            Err(vec![topo::ValidationError::TangentNotIntrinsic {
                edge: seam
            }]),
            "{form}: the hand-stated conventional form is a defect"
        );
    }
}

/// **The transverse arm, alike, and keyed on the form** (ruling 1 of the
/// third review; D2): a brick's edge, two planes at a right angle,
/// restated by hand in a conventional form refuses
/// `TransverseNotIntrinsic` whoever stated it — as their pair, as a
/// derived image in one plane's chart, and as the pair carrying a
/// sketch declaration of the edge.
#[test]
fn a_conventional_form_stated_over_a_corner_is_a_defect() {
    let cube = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    let point = |v| *cube.get_point(cube.get_vertex(v).unwrap().point).unwrap();
    // The top edge on `y = 0`, which a segment of the sketch at `z = 1`
    // declares.
    let (edge, curve) = cube
        .edges()
        .find_map(|(k, e)| {
            let (start, end) = cube.edge_vertices(k)?;
            let (p0, p1) = (point(start), point(end));
            let top = (p0.z, p1.z, p0.y, p1.y) == (1.0, 1.0, 0.0, 0.0);
            let c = cube.get_curve_geom(e.curve)?.certified()?;
            (top && c.description().pair().is_some()).then(|| (k, c.clone()))
        })
        .expect("the brick's top edge on y = 0, between two planes");
    assert!(
        !curve.authority().is_declared(),
        "the brick's edge is derived"
    );
    let pair = curve.description().pair().unwrap();
    let mut declared_pair = curve.restated_on_pair(pair);
    let (p0, p1) = (
        declared_pair.carrier.eval(declared_pair.param_start),
        declared_pair.carrier.eval(declared_pair.param_end),
    );
    declared_pair.description = geom_brep::EdgeDescriptionSpec::OnPair {
        pair,
        declared: Some(geom_brep::MappedCurve::whole(
            geom_brep::MappedSource::PlacedSegment {
                segment: geom_brep::SketchSegment::Line(
                    geom_brep::SketchLine::through(
                        Point2::new(p0.x, p0.y),
                        Point2::new(p1.x, p1.y),
                    )
                    .expect("two distinct points"),
                ),
                place: geom_core::Affine3::translation(Vec3::new(0.0, 0.0, 1.0)),
            },
        )),
    };
    for (form, spec) in [
        ("OnPair", curve.restated_on_pair(pair)),
        ("Chart", curve.restated_in_chart(pair.keys()[0])),
        ("declared OnPair", declared_pair),
    ] {
        let mut restated = cube.clone();
        restated
            .set_edge_curve(edge, spec, tol())
            .unwrap_or_else(|e| panic!("{form}: the restatement certifies: {e:?}"));
        assert_eq!(
            topo::validate_geometric(&restated, tol()),
            Err(vec![topo::ValidationError::TransverseNotIntrinsic { edge }]),
            "{form}: the hand-stated conventional form is a defect"
        );
    }
}

/// **A wrap edge is outside the rule.** A one-segment circle extrudes
/// to one cylinder wall, whose strut is a wrap image in the wall's
/// chart: its two halves bound the one face, so check 4 makes no demand
/// of it, and the drum is clean.
#[test]
fn a_wrap_seam_is_left_alone() {
    let one_segment = profile::RawLoop::new([(
        Point2::new(1.0, 0.0),
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: std::f64::consts::TAU,
        }),
    )]);
    let plate = extruded(vec![one_segment], 0.0, 1.0).body;
    let wraps: Vec<EdgeKey> = plate
        .edges()
        .filter(|(_, e)| {
            plate
                .get_curve_geom(e.curve)
                .and_then(topo::CurveGeom::certified)
                .is_some_and(
                    |c| matches!(c.description(), geom_brep::EdgeDescription::Chart(ch) if ch.wrap),
                )
        })
        .map(|(k, _)| k)
        .collect();
    assert_eq!(wraps.len(), 1, "the drum's wall has one wrap strut");
    assert_eq!(topo::validate_geometric(&plate, tol()), Ok(()));
}

/// `built` moved through the carries that keep tier 3's facts: a turn about
/// a generic axis, a mirror across a generic plane, a mirror then a turn, a
/// turn then a mirror, and two mirrors.
fn images(built: &topo::AtRestBody<f64>) -> [(&'static str, topo::AtRestBody<f64>); 5] {
    use geom_core::Affine3;
    use topo::FinishedBody;
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let other = Vec3::new(-2.0, 0.5, 1.0) * (1.0 / 5.25_f64.sqrt());
    let turn = |b: &topo::AtRestBody<f64>| {
        b.moved(
            &geom_core::test_support::rigid(
                &Affine3::rotation_about_axis(Point3::new(0.3, 0.1, -0.2), axis, 0.7),
                tol(),
            ),
            tol(),
        )
        .unwrap()
    };
    let mirror = |b: &topo::AtRestBody<f64>, n: Vec3<f64>| {
        b.mirrored(
            &topo::Reflection::across(Point3::new(0.1, -0.2, 0.3), n, tol()).unwrap(),
            tol(),
        )
        .unwrap()
    };
    [
        ("turned", turn(built)),
        ("mirrored", mirror(built, axis)),
        ("mirrored then turned", turn(&mirror(built, axis))),
        ("turned then mirrored", mirror(&turn(built), other)),
        ("mirrored twice", mirror(&mirror(built, axis), other)),
    ]
}

/// **A moved body's kept ties are what tier 3 reads afresh off the
/// image, field for field**: the plane tangent to a hole
/// (`plate ∪ cutter`) under a turn about a generic axis, a mirror across a
/// generic plane, a mirror then a turn, a turn then a mirror, and two
/// mirrors; its ties carried by the move (`Tier3Facts::moved`) against a
/// fresh tier 3 read of the image.
///
/// At each vertex the carried and fresh ties are as many, and each carried
/// one has a fresh one on the same two edges in the same order, agreeing on
/// the sides, the ends, the ray with its sign, `across`, the parting, `parting_dir`
/// (what the second-order arm reads), `kappa_rel`, the arm and the horn.
/// Red if a move leaves a tie's directions where they were, a mirror leaves
/// one direction un-negated (`parting_dir` included), or a mirror leaves its
/// sides or edges in the order they arrived. Adopted from the delta
/// review's probe.
#[test]
fn the_moved_tie_fact_matches_a_fresh_read_of_the_image() {
    let plate = finished("the holed plate", plate_with_hole(), tol());
    let cutter = finished(
        "the cutter",
        brick::<f64>((1.0, 4.0), (-4.0, 4.0), (-1.0, 2.0), tol()),
        tol(),
    );
    let built = match topo::union(&plate, &cutter, tol()) {
        Ok(topo::BooleanResult::Body(b)) => finished("plate ∪ cutter", b.body, tol()),
        other => panic!("plate ∪ cutter: {other:?}"),
    };
    let poses = images(&built);
    let close = |a: Vec3<f64>, b: Vec3<f64>| (a - b).norm() < 1e-9 * b.norm().max(1.0);
    let mut read = 0;
    let mut bad = Vec::new();
    for (what, moved) in &poses {
        let body: Body<f64> = moved.clone().into_body();
        let fresh = topo::geometric(&body, tol()).expect("the image is at rest");
        let carried = moved.geometric();
        for (vertex, _) in body.vertices() {
            let (cs, fs) = (carried.facts().ties(vertex), fresh.facts().ties(vertex));
            if cs.len() != fs.len() {
                bad.push(format!(
                    "{what}: {vertex:?} carried {} fresh {}",
                    cs.len(),
                    fs.len()
                ));
            }
            for c in cs {
                read += 1;
                let Some(f) = fs.iter().find(|f| f.edges() == c.edges()) else {
                    bad.push(format!(
                        "{what}: no fresh tie on {:?} in that order (fresh {:?})",
                        c.edges(),
                        fs.iter().map(|f| f.edges()).collect::<Vec<_>>()
                    ));
                    continue;
                };
                let mut no = |field: &str, ok: bool| {
                    if !ok {
                        bad.push(format!(
                            "{what} {vertex:?}: {field}: carried {c:?} fresh {f:?}"
                        ));
                    }
                };
                no("sides", c.sides() == f.sides());
                no("from_start", c.from_start() == f.from_start());
                no("ray (signed)", close(c.ray(), f.ray()));
                no("across", close(c.across(), f.across()));
                no("parting", close(c.parting(), f.parting()));
                no("parting_dir", close(c.parting_dir(), f.parting_dir()));
                no("kappa_rel", (c.kappa_rel() - f.kappa_rel()).abs() < 1e-9);
                no("arm", (c.arm().length() - f.arm().length()).abs() < 1e-9);
                no("horn", c.horn() == f.horn());
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} mismatches:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(read >= 20, "the ties read: {read}");
}

/// **A moved body's edges along a face are what tier 3 reads afresh off the
/// image**: each half of a bored tube split by a plane touching the bore's
/// rim at its seam, through every image ([`images`]). At each vertex the
/// carried facts and the fresh ones are the same set: the half-edge, the
/// edge, the end it leaves by, the face and the side. Red if a move drops
/// one, or a mirror leaves its half-edge the old one or turns its side over.
#[test]
fn a_moved_edge_along_a_face_matches_a_fresh_read_of_the_image() {
    let mut read = 0;
    for half in crate::a_tied_vertex_is_kept_as_a_fact::bore_rim_halves_at(0.0, 1.0).0 {
        for (what, moved) in &images(&half) {
            let body: Body<f64> = moved.clone().into_body();
            let fresh = topo::geometric(&body, tol()).expect("the image is at rest");
            let carried = moved.geometric();
            for (vertex, _) in body.vertices() {
                let [c, f] = [carried.facts(), fresh.facts()].map(|facts| {
                    let mut at: Vec<_> = facts
                        .edges_along(vertex)
                        .iter()
                        .map(|a| (a.side(), a.edge(), a.from_start(), a.face(), a.outward()))
                        .collect();
                    at.sort_unstable();
                    at
                });
                assert_eq!(c, f, "{what} {vertex:?}: carried, then fresh");
                read += c.len();
            }
        }
    }
    assert!(read >= 5, "the edges along a face read: {read}");
}
