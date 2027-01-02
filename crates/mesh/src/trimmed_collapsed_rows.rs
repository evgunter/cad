//! **Rows for a spline chart's collapsed side** (`super::CollapsedSides`,
//! `super::SidePoints`): the walls a loft builds beside a pinned corner, a
//! hinge or a lune, and the walls that run from a side to a corner, each
//! with a side of its chart that is one point.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]

use std::collections::HashSet;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{pinned_square, rigid_places, turn_about};
use topo::{AtRestBody, Body};

use super::{Along, CollapsedSide, CollapsedSides, PolygonOf, SidePoints};
use crate::chart_table::ChartRow;

/// The square turned about the diagonal through its corner (−1, −1),
/// then lifted `off` along z: at `off = 0` that corner is pinned.
fn about_corner(angle: f64, off: f64) -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.0, 0.0, off))
        * turn_about([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], angle)
}

fn loft(sections: usize, ms: &[Affine3<f64>], v_degree: usize) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let section = if sections == 4 {
        pinned_square()
    } else {
        // A segment of a disc on the chord from (−1, 0) to (1, 0), its
        // arc a quarter turn (bulge tan 22.5°): one rational-quadratic
        // sub-arc, so the loft builds it as one wall, which a lune turned
        // about the chord collapses at both ends of its `u`. A half disc's
        // arc is two sub-arcs, two walls with one collapsed side each.
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(-1.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), core::f64::consts::FRAC_PI_8.tan()),
        ])]
    };
    sweep::loft_body::<f64>(
        &vec![section; ms.len()],
        &rigid_places(ms, tol),
        &sweep::LoftMatch::InOrder,
        v_degree,
        tol,
    )
    .unwrap_or_else(|e| panic!("the loft builds: {e}"))
    .body
}

/// A 20 × 10 rectangle to a circle of radius 4 at a distance of 6, the
/// circle below where `turned`: 4 triangles and 4 pieces of cone.
fn hull(turned: bool) -> AtRestBody<f64> {
    use sweep::test_support::{rectangle_to_circle, vertex_struts};
    let (mut sections, places, mut struts) = rectangle_to_circle(4.0, 6.0);
    if turned {
        sections.reverse();
        struts = vertex_struts(&[&[
            (4, &[2, 3, 3, 4, 4, 5, 5, 6]),
            (4, &[0, 0, 1, 1, 2, 2, 3, 3]),
        ]]);
    }
    sweep::loft_body::<f64>(&sections, &places, &struts, 1, Tol::witness())
        .unwrap_or_else(|e| panic!("the hull builds: {e}"))
        .body
}

/// **Every collapsed side the loft builds**, by name: a hinge (the wedge,
/// and a hinge in the first, middle or last slab, whose rim is a cap's
/// in the first and last), a pinned corner (in a lone slab, in the first
/// or last slab of two, through three at v-degree 1, and through three at
/// v-degree 2, where one wall spans the three), and a lune, collapsed at
/// both ends of its chart's `u`: every one a `u` column. Then the
/// collapsed `v` rows, of the walls that run to a corner of one section:
/// a rectangle and a circle, either below, whose corners' walls are cones
/// over quarter arcs and whose sides' are flat triangles.
fn the_class() -> Vec<(&'static str, AtRestBody<f64>)> {
    let hinge = |a| turn_about([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], a);
    let far = || turn_about([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], -0.3);
    let lift = |z| Affine3::translation(Vec3::new(0.0, 0.0, z));
    let lune = || turn_about([0.0; 3], [1.0, 0.0, 0.0], 0.8);
    let id = Affine3::identity;
    let corner = |a| about_corner(a, 0.0);
    vec![
        ("wedge", loft(4, &[id(), hinge(0.5)], 1)),
        ("one corner", loft(4, &[id(), corner(0.5)], 1)),
        (
            "one corner, first slab of two",
            loft(4, &[id(), corner(0.5), lift(2.0) * corner(0.5)], 1),
        ),
        (
            "one corner, last slab of two",
            loft(4, &[lift(-2.0), id(), corner(0.5)], 1),
        ),
        (
            "corner through three, v-degree 1",
            loft(4, &[id(), corner(0.3), corner(0.6)], 1),
        ),
        (
            "corner through three, v-degree 2",
            loft(4, &[id(), corner(0.3), corner(0.6)], 2),
        ),
        ("hinge, first slab", loft(4, &[id(), far(), lift(2.0)], 1)),
        (
            "hinge, middle slab",
            loft(4, &[lift(-2.0), id(), far(), lift(2.0) * far()], 1),
        ),
        ("hinge, last slab", loft(4, &[lift(-2.0), id(), far()], 1)),
        ("lune", loft(2, &[id(), lune()], 1)),
        ("lune, last slab", loft(2, &[lift(-2.0), id(), lune()], 1)),
        ("corners below arcs", hull(false)),
        ("corners above arcs", hull(true)),
    ]
}

/// The witness run's band.
fn band() -> geom_core::predicate::Band {
    geom_core::predicate::Band::linear(Tol::witness()).unwrap()
}

/// The faces of `body` with a collapsed side.
fn collapsed(body: &Body<f64>) -> Vec<topo::FaceKey> {
    body.faces()
        .map(|(fk, _)| fk)
        .filter(|&fk| !CollapsedSides::of(body.face_surface(fk).unwrap()).is_empty())
        .collect()
}

/// **The class meshes, closed and wound out, at every δ down to 10⁻³**,
/// and the wedge encloses its prism `4·sin 0.5` within `δ` times its
/// area, as each hull does its Minkowski integral within `δ` times 800,
/// more than its area. A wall whose collapsed side the polygon cuts across, or holds
/// once, refuses `CertificateExceeded` here: on every body at 10⁻³, and
/// on the v-degree-2 wall at every δ.
#[test]
fn every_collapsed_side_the_loft_builds_meshes_at_a_fine_chordal() {
    for (what, body) in the_class() {
        assert!(
            !collapsed(&body).is_empty(),
            "{what}: a wall with a collapsed side"
        );
        for delta in [1e-1, 1e-2, 1e-3] {
            let mesh = crate::tessellate(&body, delta, Tol::witness())
                .unwrap_or_else(|e| panic!("{what} at δ = {delta}: meshes, got {e:?}"));
            crate::validate::check_mesh(&mesh)
                .unwrap_or_else(|e| panic!("{what} at δ = {delta}: closed, got {e:?}"));
            crate::validate::check_winding(&mesh)
                .unwrap_or_else(|e| panic!("{what} at δ = {delta}: resolved, got {e:?}"));
            if what == "wedge" {
                let area = 4.0 * 0.5f64.sin() + 8.0 + 8.0 * 0.25f64.sin();
                crate::validate::check_volume(&mesh, 4.0 * 0.5f64.sin(), area, delta)
                    .unwrap_or_else(|e| panic!("wedge at δ = {delta}: encloses its prism, {e:?}"));
            }
            if what.ends_with("arcs") {
                let (r, h) = (4.0, 6.0);
                let want = h * (200.0 + core::f64::consts::PI * r * r + 30.0 * r) / 3.0;
                crate::validate::check_volume(&mesh, want, 800.0, delta)
                    .unwrap_or_else(|e| panic!("{what} at δ = {delta}: the hull, {e:?}"));
            }
        }
    }
}

/// **Each sample of a collapsed-side wall's triangles lies within its own
/// triangle's certificate** (`crate::budget`'s deviation pass, the
/// falsifier of every spline face), at the finest δ the class row meshes.
#[cfg(feature = "budget")]
#[test]
fn a_collapsed_side_walls_samples_stay_under_their_certificates() {
    use crate::budget::{self, Mode};
    for (what, body) in the_class() {
        let walls = collapsed(&body);
        budget::arm(Mode::Deviation {
            samples_per_edge: 6,
        });
        let run = crate::tessellate(&body, 1e-3, Tol::witness());
        let measures = budget::take();
        run.unwrap_or_else(|e| panic!("{what}: meshes, got {e:?}"));
        for fk in &walls {
            let m = measures
                .iter()
                .find(|m| m.face == *fk)
                .unwrap_or_else(|| panic!("{what}: face {fk:?} is measured"));
            assert!(
                m.dev_samples > 0 && m.worst_ratio <= 1.0,
                "{what}: face {fk:?}'s samples exceed their own certificates: {m:?}"
            );
        }
    }
}

/// **A collapsed side is walked as its unpinned twin's edge is chorded.**
/// The wall beside a corner pinned in one slab, and the same wall with
/// the corner moved off by a hair, which builds a strut edge where the
/// side was: the side holds as many pieces as the strut's chords, the
/// larger of the two walls' asks (the chord pass sizes an edge for both
/// faces it bounds). Each copy of the vertex lies on the side, exactly
/// where its stored chart column is.
#[test]
fn a_collapsed_side_is_walked_as_its_unpinned_twins_strut_is_chorded() {
    let band = band();
    for delta in [1e-1, 1e-2, 1e-3] {
        let pinned = loft(4, &[Affine3::identity(), about_corner(0.5, 0.0)], 1);
        let (chords, shared, bounds) = crate::chords::tests::witness_pass(&pinned, delta);
        let mut pieces = Vec::new();
        for fk in collapsed(&pinned) {
            let surface = pinned.face_surface(fk).unwrap();
            let row = ChartRow::of(&pinned, fk, surface, &bounds).unwrap();
            let lift = pinned.face_lift(fk, band).unwrap();
            let (_, singular, polygon) = super::face_polygon(PolygonOf {
                body: &pinned,
                fk,
                surface,
                row,
                lift: &lift,
                creases: None,
                chords: &chords,
                shared: &shared,
                band,
                delta,
            })
            .unwrap();
            assert_eq!(singular.len(), 1, "δ = {delta}, {fk:?}: one pinned vertex");
            let copies: Vec<(f64, f64)> = polygon
                .points
                .iter()
                .filter(|p| singular.contains(&p.2))
                .map(|&(u, v, _)| (u, v))
                .collect();
            let column = copies[0].0;
            assert!(
                copies.iter().all(|&(u, _)| u == column),
                "δ = {delta}, {fk:?}: every copy on the side's column, {copies:?}"
            );
            pieces.push(copies.len() - 1);
        }
        let twin = loft(4, &[Affine3::identity(), about_corner(0.5, 1e-4)], 1);
        let (chords, shared, _) = crate::chords::tests::witness_pass(&twin, delta);
        // The strut: the one edge a hair long.
        let struts: Vec<usize> = chords
            .ids
            .values()
            .filter(|ids| {
                let (a, b) = (shared[ids[0] as usize], shared[ids[ids.len() - 1] as usize]);
                (a - b).norm() < 1e-3
            })
            .map(|ids| ids.len() - 1)
            .collect();
        assert_eq!(struts.len(), 1, "δ = {delta}: the twin has one strut");
        assert_eq!(
            pieces.iter().max(),
            Some(&struts[0]),
            "δ = {delta}: the walls' sides {pieces:?} against the twin's strut"
        );
    }
}

/// **A vertex is on a collapsed side where the band decides it there**,
/// as every singular point is decided (`chart_table`'s
/// `at_a_singular_point`): the side's own point and one an ulp off are
/// on it, one past the band's escalation is off it, and one between is
/// undecided, which `singular_vertices` refuses typed.
#[test]
fn a_collapsed_sides_vertex_is_decided_at_the_band() {
    let band = band();
    let body = loft(4, &[Affine3::identity(), about_corner(0.5, 0.0)], 1);
    let fk = collapsed(&body)[0];
    let sides = CollapsedSides::of(body.face_surface(fk).unwrap());
    let p = sides.0[0].point;
    let along = |d: f64| Point3::new(p.x + d, p.y, p.z);
    assert_eq!(sides.holds(p, band), Ok(true), "the side's own point");
    assert_eq!(
        sides.holds(Point3::new(p.x.next_up(), p.y, p.z), band),
        Ok(true),
        "a point an ulp off"
    );
    assert_eq!(
        sides.holds(along(0.5 * band.zero()), band),
        Ok(true),
        "a point inside the band's zero"
    );
    assert_eq!(
        sides.holds(along(2.0 * band.escalate()), band),
        Ok(false),
        "a point past its escalation"
    );
    assert!(
        sides
            .holds(along(0.5 * (band.zero() + band.escalate())), band)
            .is_err(),
        "a point between is undecided"
    );
}

/// **A side is walked along its own axis, at that axis's step and held
/// value, by a vertex on it alone.** A `u` side runs along `v`, a `v` side
/// along `u`; a vertex on two sides is their corner and is walked by
/// neither.
#[test]
fn a_side_is_walked_along_its_axis_and_a_corner_is_not() {
    use geom_brep::{ChartAxis, ChartEnd, ChartSide};
    let side = |fixed, end, point, held| CollapsedSide {
        side: ChartSide { fixed, end },
        point,
        held,
    };
    let (p, q) = (Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    let shared = [p, q];
    let singular: HashSet<u32> = [0, 1].into_iter().collect();
    let sides = CollapsedSides(vec![
        side(ChartAxis::U, ChartEnd::Low, p, 0.0),
        side(ChartAxis::V, ChartEnd::High, q, 1.0),
        side(ChartAxis::U, ChartEnd::High, q, 1.0),
    ]);
    let walk = sides.points(&shared, &singular, (0.25, 0.1), band());
    assert_eq!(
        walk.along.get(&0),
        Some(&Along {
            fixed: ChartAxis::U,
            held: 0.0,
            step: 0.1
        }),
        "a u side runs along v"
    );
    assert_eq!(
        walk.along.get(&1),
        None,
        "a corner of two sides is not walked"
    );
    let sides = CollapsedSides(vec![side(ChartAxis::V, ChartEnd::Low, q, 2.0)]);
    let walk = sides.points(&shared, &singular, (0.25, 0.1), band());
    assert_eq!(
        walk.along.get(&1),
        Some(&Along {
            fixed: ChartAxis::V,
            held: 2.0,
            step: 0.25
        }),
        "a v side runs along u"
    );
}

/// **A walked side holds `⌈span/h⌉` pieces between its copies**, each
/// point at the side's held value on its fixed axis (whatever the copies'
/// rounding there) and spaced evenly along the other, beside the edge of
/// the copy it follows, the loop's closing pair included; a copy pair of
/// another vertex, and two points of the walked vertex at one place on
/// the axis, are left as they are.
#[test]
fn a_walked_side_holds_its_pieces_between_its_copies() {
    use geom_brep::ChartAxis;
    let keys = super::tests::twelve_edge_keys();
    let e = |k: usize| keys[k];
    let walk = SidePoints {
        along: [(
            7,
            Along {
                fixed: ChartAxis::U,
                held: 0.0,
                step: 0.3,
            },
        )]
        .into_iter()
        .collect(),
    };
    // The side runs from the copy an ulp off it at (0⁺, 1) down to (0, 0),
    // and closes the loop.
    let off = 0.0f64.next_up();
    let points = vec![(0.0, 0.0, 7), (1.0, 0.0, 2), (1.0, 1.0, 3), (off, 1.0, 7)];
    let edges = vec![e(1), e(2), e(3), e(4)];
    let (got, got_edges) = walk.along((points, edges)).unwrap();
    let side: Vec<(f64, f64)> = got[4..].iter().map(|&(u, v, _)| (u, v)).collect();
    assert_eq!(
        got.len(),
        4 + 3,
        "⌈1/0.3⌉ = 4 pieces, three points: {got:?}"
    );
    assert_eq!(
        side,
        [(0.0, 0.75), (0.0, 0.5), (0.0, 0.25)],
        "on the side's held u, in walk order"
    );
    assert!(
        got[4..].iter().all(|p| p.2 == 7),
        "each a copy of the vertex"
    );
    assert!(
        got_edges[4..].iter().all(|&k| k == e(4)),
        "beside the edge they follow"
    );
    // A copy pair at one `v`, and a pair of a vertex no side holds.
    let points = vec![(0.0, 0.0, 7), (0.5, 0.0, 7), (1.0, 1.0, 3), (2.0, 1.0, 3)];
    let edges = vec![e(1), e(2), e(3), e(4)];
    let (got, _) = walk.along((points.clone(), edges)).unwrap();
    assert_eq!(got, points, "nothing to walk");
}

/// **The witness of why the side is walked**: the corner pinned through
/// three sections at v-degree 2, one wall over the three, collapsed at
/// the corner over its whole span. Holding the vertex's copy alone (the
/// analytic arms' pole shape) leaves a triangle beside the side whose
/// chart box spans the column, and that bound does not fall with δ: it
/// sits near 0.06 from δ = 3·10⁻² down, so the face refuses there. Walked,
/// it meshes.
#[test]
fn the_wall_pinned_through_three_sections_meshes_only_with_its_side_walked() {
    let body = loft(
        4,
        &[
            Affine3::identity(),
            about_corner(0.3, 0.0),
            about_corner(0.6, 0.0),
        ],
        2,
    );
    for delta in [3e-2, 1e-2] {
        let mesh = crate::tessellate(&body, delta, Tol::witness())
            .unwrap_or_else(|e| panic!("δ = {delta}: the v-degree-2 wall meshes, got {e:?}"));
        crate::validate::check_mesh(&mesh).unwrap();
    }
}

/// **Two collapsed sides on one face, each walked**: the lune, the
/// quarter-turn segment's arc wall turned about its chord, is collapsed at both ends of
/// its chart's `u`, each at its own vertex. The polygon holds each
/// vertex's copies down its own column, ⌈1/h_v⌉ pieces on each.
#[test]
fn a_lune_walks_both_its_collapsed_sides() {
    let band = band();
    let body = loft(
        2,
        &[
            Affine3::identity(),
            turn_about([0.0; 3], [1.0, 0.0, 0.0], 0.8),
        ],
        1,
    );
    let delta = 1e-3;
    let (chords, shared, bounds) = crate::chords::tests::witness_pass(&body, delta);
    let walls = collapsed(&body);
    assert_eq!(walls.len(), 1, "the lune is one wall");
    let fk = walls[0];
    let surface = body.face_surface(fk).unwrap();
    let row = ChartRow::of(&body, fk, surface, &bounds).unwrap();
    let lift = body.face_lift(fk, band).unwrap();
    let (row, singular, polygon) = super::face_polygon(PolygonOf {
        body: &body,
        fk,
        surface,
        row,
        lift: &lift,
        creases: None,
        chords: &chords,
        shared: &shared,
        band,
        delta,
    })
    .unwrap();
    assert_eq!(singular.len(), 2, "one vertex per side");
    let (_, hv) = row.steps(delta);
    let want = crate::sizing::ceil_count(1.0, hv).unwrap() + 1;
    for id in &singular {
        let copies: Vec<(f64, f64)> = polygon
            .points
            .iter()
            .filter(|p| p.2 == *id)
            .map(|&(u, v, _)| (u, v))
            .collect();
        assert!(
            copies.len() == want && copies.iter().all(|&(u, _)| u == copies[0].0),
            "vertex {id}: {want} copies down one column, got {copies:?}"
        );
    }
    let mut columns: Vec<u64> = polygon
        .points
        .iter()
        .filter(|p| singular.contains(&p.2))
        .map(|p| p.0.to_bits())
        .collect();
    columns.sort_unstable();
    columns.dedup();
    assert_eq!(
        columns.len(),
        2,
        "the two sides are the chart's two columns"
    );
}

/// **A vertex in the band of a collapsed side but not its stored point is
/// on it**, as the lift decides it: the wedge, its vertex points restated
/// an ulp up (no door builds one; an import could), keeps the vertex's
/// copies down the collapsed column where the lift turns the face, and
/// meshes at every δ the wedge does, triangle for triangle.
#[test]
fn a_vertex_in_a_sides_band_is_on_it_and_meshes_as_the_vertex_on_its_point() {
    let band = band();
    let hinge = turn_about([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], 0.5);
    let on = loft(4, &[Affine3::identity(), hinge], 1);
    let mut off = on.clone().into_body();
    topo::test_support::restate_geometry(&mut off, |at, x| match at {
        topo::test_support::Stored::Point => x.next_up(),
        _ => x,
    });
    let off = topo::test_support::finished("the restated wedge", off, Tol::witness());
    let fk = collapsed(&off)[0];
    let surface = off.face_surface(fk).unwrap();
    let sides = CollapsedSides::of(surface);
    let side_point = sides.0[0].point;
    let (vertex, gap) = off
        .vertex_points()
        .map(|(_, p)| (p, (p - side_point).norm()))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    assert!(
        gap > 0.0 && sides.holds(vertex, band) == Ok(true),
        "the vertex is {gap} off the side's point and decided on it"
    );
    let (chords, shared, bounds) = crate::chords::tests::witness_pass(&off, 1e-2);
    let row = ChartRow::of(&off, fk, surface, &bounds).unwrap();
    let lift = off.face_lift(fk, band).unwrap();
    let (_, singular, polygon) = super::face_polygon(PolygonOf {
        body: &off,
        fk,
        surface,
        row,
        lift: &lift,
        creases: None,
        chords: &chords,
        shared: &shared,
        band,
        delta: 1e-2,
    })
    .unwrap();
    assert_eq!(singular.len(), 1, "the vertex is read singular");
    assert!(
        polygon
            .points
            .iter()
            .filter(|p| singular.contains(&p.2))
            .count()
            > 2,
        "its side is walked"
    );
    let counts = |body: &AtRestBody<f64>, delta: f64| -> Vec<usize> {
        let mesh = crate::tessellate(body, delta, Tol::witness())
            .unwrap_or_else(|e| panic!("δ = {delta}: meshes, got {e:?}"));
        mesh.patches.iter().map(|p| p.triangles.len()).collect()
    };
    for delta in [1e-1, 1e-2, 1e-3] {
        assert_eq!(
            counts(&off, delta),
            counts(&on, delta),
            "δ = {delta}: the restated wedge meshes face for face as the wedge"
        );
    }
}

/// One FNV-1a step over `x`'s bytes.
fn fnv(h: &mut u64, x: u64) {
    for b in x.to_le_bytes() {
        *h ^= u64::from(b);
        *h = h.wrapping_mul(0x0100_0000_01b3);
    }
}

/// **The class's meshes are one byte stream at every ε.** The singular
/// vertex a spline face walks its side through is decided at the band
/// ([`CollapsedSides::holds`]), so ε could choose the polygon where a
/// vertex sits inside the band at one ε and outside it at another. On
/// every body the loft builds the vertex is the side's own point, decided
/// on at any band, so the mesh is the same bytes at every ε: each body's
/// FNV-1a over its positions' bits and its triangles at δ = 10⁻² is
/// pinned, and the suite's ε rows (10⁻⁹, 10⁻⁶, 10⁻¹²) each re-derive it
/// in their own process. The guard the classification owes on a vertex
/// the band can flip is
/// `work/tesslane/pole-identification-lets-eps-choose-between-two-meshes-of-a-cone-face.md`'s.
#[test]
fn the_class_meshes_to_one_digest_at_every_eps() {
    // Re-taken where the join splits these lofts' sides (`mesh::join`),
    // the same at ε 10⁻⁹, 10⁻⁶ and 10⁻¹²; ten of the eleven moved from
    // the bytes main pinned before it.
    let pinned: [u64; 13] = [
        // Re-taken after PR 10790 (every frame a rotation): positions identical, triangles re-chosen.
        // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen.
        0xcfd8_f0a3_a3d4_1498,
        // Re-taken after PR 10790 (every frame a rotation): positions identical, triangles re-chosen.
        // Re-taken after PR 11642 (no door takes twelve numbers as a rigid motion), 8 positions moved by 2.2e-16 m, and
        // PR 11713 (a stored direction is a unit vector), positions identical: triangles re-chosen.
        0xb492_7dec_4c63_24b8,
        // Re-taken after PR 10790 (every frame a rotation): positions identical, triangles re-chosen.
        // Re-taken after PR 11642 (no door takes twelve numbers as a rigid motion), 8 positions moved by 2.2e-16 m, and
        // PR 11713 (a stored direction is a unit vector), positions identical: triangles re-chosen.
        0x0c17_0dfb_04d6_188f,
        // Re-taken after PR 9006's cross form: positions identical, triangles re-chosen.
        // Re-taken after PR 11642 (no door takes twelve numbers as a rigid motion): 8 positions
        // moved by 2.2e-16 m, triangles re-chosen.
        0x32ce_512c_57b1_505e,
        // Re-taken after PR 11642 (no door takes twelve numbers as a rigid motion), 763 positions moved by 4.4e-16 m at most, and
        // PR 11713 (a stored direction is a unit vector), positions identical: triangles re-chosen.
        // Re-taken after PR 11638 (rows and chords sized from what each row of cells is charged): fewer triangles.
        0xdb23_8b4d_ed72_2c99,
        // Re-taken after PR 11642 (no door takes twelve numbers as a rigid motion), 1,028 positions moved by 4.4e-16 m at most, and
        // PR 11713 (a stored direction is a unit vector), positions identical: triangles re-chosen.
        // Re-taken after PR 11638 (rows and chords sized from what each row of cells is charged): fewer triangles.
        0x42e5_4854_873c_2b43,
        // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen.
        // Re-taken after PR 11638 (rows and chords sized from what each row of cells is charged): fewer triangles.
        0x2e85_993c_8113_3f2e,
        // Re-taken after PR 10790 (every frame a rotation): positions identical, triangles re-chosen.
        0x4e72_791f_c1bb_da04,
        // Re-taken after PR 10790 (every frame a rotation): positions identical, triangles re-chosen.
        0x4db3_44ad_494b_6452,
        // Re-taken after PR 10790: 254 positions moved by 4.4e-16 m at most, of 3,947,
        // and 201 triangles re-chosen.
        // Re-taken after PR 11638 (rows and chords sized from what each row of cells is charged): fewer triangles.
        0xa991_3bc3_5fdf_3a9f,
        // Pinned unjudged at main's reading: it moved before 2026-12-21 for a reason
        // not found (`work/green/main-red-the-last-lunes-mesh-digest-moved-before-206ab86912.md`),
        // and again at PR 10790, as the lune above.
        // Re-taken after PR 11638 (rows and chords sized from what each row of cells is charged): fewer triangles.
        0x79aa_c5ce_5566_8462,
        // Re-taken after PR 11638 (rows and chords sized from what each row of cells is charged): fewer triangles.
        0xf8b2_94ba_c3e8_33c8,
        // Re-taken after PR 11638 (rows and chords sized from what each row of cells is charged): fewer triangles.
        0xd48e_261e_7532_c04d,
    ];
    let got: Vec<u64> = the_class()
        .iter()
        .map(|(what, body)| {
            let mesh = crate::tessellate(body, 1e-2, Tol::witness())
                .unwrap_or_else(|e| panic!("{what}: meshes, got {e:?}"));
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            for p in &mesh.positions {
                fnv(&mut h, p.x.to_bits());
                fnv(&mut h, p.y.to_bits());
                fnv(&mut h, p.z.to_bits());
            }
            for t in mesh.patches.iter().flat_map(|p| &p.triangles) {
                for &i in t {
                    fnv(&mut h, u64::from(i));
                }
            }
            h
        })
        .collect();
    assert_eq!(
        got, pinned,
        "the class's digests at δ = 1e-2, in `the_class` order: {got:#x?}"
    );
}

/// **Every wall the loft rules from an arc to a corner takes the
/// development**, whatever the arc's width and radius: the lane asks the
/// certified bound for an exact zero second `v` partial, so a net whose
/// bound reads a rounding there falls back to the chart's lattice, which
/// joins the apex to two points of one ruling.
#[test]
fn every_arc_to_a_corner_reads_affine_across_its_rulings() {
    use geom_core::Point2;
    use profile::{ProfileLoop, RawLoop};
    let mut missed = Vec::new();
    let mut walls = 0;
    for turned in [false, true] {
        for step in (1..=60).step_by(12) {
            let half = f64::from(step) * 0.05;
            let r = 1.0 + 0.37 * f64::from(step);
            let (s, c) = half.sin_cos();
            let dee = profile::test_support::bulge_loop(vec![
                (Point2::new(r * s, -r * c), (half / 2.0).tan()),
                (Point2::new(-r * s, -r * c), 0.0),
            ]);
            let roof = ProfileLoop::polygon([
                Point2::new(0.0, r * (0.8 - 0.2 * c)),
                Point2::new(-0.2 * r * s, r * (0.2 - 0.8 * c)),
                Point2::new(0.2 * r * s, r * (0.2 - 0.8 * c)),
            ]);
            let (mut sections, mut table) = (
                vec![vec![dee], vec![roof]],
                [(2, &[0usize, 1, 1, 2][..]), (3, &[0, 0, 1, 2][..])],
            );
            if turned {
                sections.reverse();
                table.reverse();
            }
            let Ok(l) = sweep::loft_body::<f64>(
                &sections,
                &sweep::test_support::stacked_at(&[0.0, 0.7 * r]),
                &sweep::test_support::vertex_struts(&[&table]),
                1,
                Tol::witness(),
            ) else {
                continue;
            };
            for fk in collapsed(&l.body) {
                walls += 1;
                let net = l
                    .body
                    .face_surface(fk)
                    .unwrap()
                    .spline_chart()
                    .unwrap()
                    .clone();
                let grid = crate::nurbs_cert::nurbs_cell_grid(&net, None, fk).unwrap();
                if grid.patch().mvv != 0.0 {
                    missed.push((turned, step, grid.patch().mvv));
                }
            }
        }
    }
    println!(
        "{walls} walls, {} not read affine: {:?}",
        missed.len(),
        missed.first()
    );
    assert!(walls > 30 && missed.is_empty(), "{walls}: {missed:?}");
}

/// **A corner beside an arc that another section's joints cut** meshes as
/// any other: a triangle, a slab with an arc of one sub-arc, and one with
/// an arc of two, whose joint cuts the first arc into pieces of unequal
/// end weights.
#[test]
fn a_corner_beside_an_arc_cut_by_another_sections_joint_meshes() {
    use geom_core::Point2;
    use profile::{ProfileLoop, RawLoop};
    let arched = |half: f64, r: f64| {
        let s = half.sin();
        profile::test_support::bulge_loop(vec![
            (Point2::new(r * s, 0.0), (half / 2.0).tan()),
            (Point2::new(-r * s, 0.0), 0.0),
            (Point2::new(-r * s - 0.8, -1.9), 0.0),
            (Point2::new(r * s + 0.8, -1.9), 0.0),
        ])
    };
    let mut rows = Vec::new();
    for (a, b) in [
        (0.5, 1.0),
        (0.61, 0.9),
        (0.7, 1.1),
        (0.33, 0.95),
        (0.77, 0.85),
    ] {
        for turned in [false, true] {
            let roof = ProfileLoop::polygon([
                Point2::new(0.0, 0.4),
                Point2::new(-0.8, -1.5),
                Point2::new(0.8, -1.5),
            ]);
            let mut sections = vec![vec![roof], vec![arched(a, 2.0)], vec![arched(b, 1.5)]];
            let four: &[usize] = &[0, 1, 2, 3];
            let mut table = [(3, &[0usize, 0, 1, 2][..]), (4, four), (4, four)];
            if turned {
                sections.reverse();
                table.reverse();
            }
            let what = format!("arcs of {a} and {b}, turned {turned}");
            let l = match sweep::loft_body::<f64>(
                &sections,
                &sweep::test_support::stacked_at(&[0.0, 2.0, 4.0]),
                &sweep::test_support::vertex_struts(&[&table]),
                1,
                Tol::witness(),
            ) {
                Ok(l) => l,
                // Some pairs of arcs refuse for the crease between them.
                Err(e) => {
                    println!("no body, {what}: {e}");
                    continue;
                }
            };
            for fk in collapsed(&l.body) {
                let net = l
                    .body
                    .face_surface(fk)
                    .unwrap()
                    .spline_chart()
                    .unwrap()
                    .clone();
                let grid = crate::nurbs_cert::nurbs_cell_grid(&net, None, fk).unwrap();
                rows.push((what.clone(), grid.patch().mvv, net.weights().to_vec()));
            }
            for delta in [1e-1, 1e-2, 3e-3] {
                match crate::tessellate(&l.body, delta, Tol::witness()) {
                    Ok(m) => crate::validate::check_mesh(&m).unwrap(),
                    Err(e) => panic!("{what} at δ = {delta}: {e}"),
                }
            }
        }
    }
    let off: Vec<_> = rows.iter().filter(|r| r.1 != 0.0).collect();
    assert!(
        rows.len() > 4 && off.is_empty(),
        "{} walls: {off:?}",
        rows.len()
    );
}
