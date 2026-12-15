//! Rows of the chord's lens (`crate::lens`): the bodies whose boundary
//! points stand in a chord's lens mesh right once the chords are cut, the
//! bodies that mesh right today take no cut, and the budget refuses typed
//! when it is spent.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::cell::Cell;

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, RawLoop as _, SketchPlane};
use topo::AtRestBody;

use crate::TessellateError;

thread_local! {
    /// The round budget a row sets ([`super::budget`]).
    pub(crate) static BUDGET: Cell<Option<usize>> = const { Cell::new(None) };
    /// The cuts the last chord pass on this thread made.
    static CUTS: Cell<usize> = const { Cell::new(0) };
    /// The (chord, boundary point) pairs that pass read: the points each
    /// chord's lens region held, over every round.
    static READ: Cell<usize> = const { Cell::new(0) };
    /// The rounds that pass took to find no point in a lens.
    static ROUNDS: Cell<usize> = const { Cell::new(0) };
}

/// Notes the boundary points one chord's lens region holds.
pub(crate) fn note_read(points: usize) {
    READ.with(|r| r.set(r.get() + points));
}

/// Notes one round's cuts.
pub(crate) fn note(cuts: usize) {
    CUTS.with(|c| c.set(c.get() + cuts));
}

/// Records the rounds of a pass that ended with no point in a lens.
pub(crate) fn record(rounds: usize) {
    ROUNDS.with(|r| r.set(rounds));
}

/// What `tessellate` at `delta` answered, and the cuts and rounds its
/// chord pass made.
struct Meshed {
    mesh: Result<crate::Mesh, TessellateError>,
    cuts: usize,
    rounds: usize,
    /// The (chord, boundary point) pairs its lens regions held.
    read: usize,
}

fn meshed(body: &AtRestBody<f64>, delta: f64) -> Meshed {
    CUTS.with(|c| c.set(0));
    READ.with(|r| r.set(0));
    ROUNDS.with(|r| r.set(usize::MAX));
    let mesh = crate::tessellate(body, delta, Tol::witness());
    Meshed {
        mesh,
        cuts: CUTS.with(Cell::get),
        rounds: ROUNDS.with(Cell::get),
        read: READ.with(Cell::get),
    }
}

/// `delta`'s mesh of `body`, closed, wound and enclosing the body's
/// volume to within its chordal deficit (`validate::check_volume`).
fn right(what: &str, body: &AtRestBody<f64>, delta: f64, mesh: &crate::Mesh) {
    assert_eq!(
        crate::validate::check_mesh(mesh),
        Ok(()),
        "{what} at δ {delta}: closed and wound"
    );
    let props = topo::test_support::pinned_volume(what, body, Tol::witness());
    assert_eq!(
        crate::validate::check_volume(mesh, props.volume, props.surface_area, delta),
        Ok(()),
        "{what} at δ {delta}: the volume"
    );
}

fn validated(loops: Vec<ProfileLoop<f64>>) -> profile::ValidatedProfile<f64> {
    Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .expect("the profile validates")
}

/// The polygon `pts` revolved a full turn about `y`.
fn turned(pts: &[(f64, f64)]) -> AtRestBody<f64> {
    let lp = ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)));
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    sweep::revolve(
        &validated(vec![lp]),
        axis,
        sweep::Revolution::Full,
        Tol::witness(),
    )
    .expect("the profile revolves")
    .body
}

/// `loops` in the xy plane, extruded `depth`.
fn plate(loops: Vec<ProfileLoop<f64>>, depth: f64) -> AtRestBody<f64> {
    let extrusion = sweep::Extrusion::Distance {
        depth,
        side: sweep::ExtrudeSide::Along,
    };
    sweep::extrude(&validated(loops), extrusion, Tol::witness())
        .expect("the plate extrudes")
        .body
}

/// A circle of radius `r` about `(cx, cy)`, wound `sense` (`1` outer,
/// `−1` a hole).
fn circle(cx: f64, cy: f64, r: f64, sense: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(cx + r, cy), sense),
        (Point2::new(cx - r, cy), sense),
    ])
}

/// A tube whose outer wall steps out from radius 0.95 to 1 through a cone
/// face of height `h` (half-angle 78.7° at `h` 0.01): at δ 0.0728 the
/// large rim takes 9 chords of 40° and the small rim 8 of 45°, and three
/// small-rim points stand in the large rim's chords' lenses.
fn frustum(h: f64) -> AtRestBody<f64> {
    turned(&[(0.5, 0.0), (0.95, 0.0), (1.0, h), (1.0, 0.5), (0.5, 0.5)])
}

/// The same tube stepping out through a flat annulus at y 0.3.
fn shoulder_ring() -> AtRestBody<f64> {
    turned(&[
        (0.5, 0.0),
        (0.95, 0.0),
        (0.95, 0.3),
        (1.0, 0.3),
        (1.0, 0.5),
        (0.5, 0.5),
    ])
}

/// The unit disc, 0.1 thick, with a hole of radius 0.01 centred 0.97 from
/// the axis at azimuth 22.5°: the middle of the rim's first chord at a
/// coarse δ, whose octagon passes 0.924 from the axis, so the hole lies
/// wholly in that chord's lens.
fn disc_with_a_hole_in_a_lens() -> (AtRestBody<f64>, (f64, f64)) {
    let a = 22.5f64.to_radians();
    let at = (0.97 * a.cos(), 0.97 * a.sin());
    (
        plate(
            vec![circle(0.0, 0.0, 1.0, 1.0), circle(at.0, at.1, 0.01, -1.0)],
            0.1,
        ),
        at,
    )
}

/// The δs where the shallow frustum's and the ring's rims take 9 and 8
/// chords and three small-rim points stand in the large rim's lenses.
const UNEQUAL: [f64; 2] = [0.0728, 0.075];

/// **The shallow frustum meshes where its rims take different counts.**
/// Uncut, the walk folds a large-rim chord over the small-rim point in its
/// lens (`FoldedTriangle`, at δ 0.0728 and 0.075); at height 0.0231 the
/// fold is strict in space though the unrolled chords do not cross. The
/// cut gives each of the three chords a point at its foot in one round.
#[test]
fn a_shallow_frustum_meshes_once_its_chords_are_cut() {
    for (h, delta) in [(0.01, UNEQUAL[0]), (0.01, UNEQUAL[1]), (0.0231, UNEQUAL[0])] {
        let body = frustum(h);
        let what = format!("the frustum of height {h}");
        let got = meshed(&body, delta);
        let mesh = got
            .mesh
            .unwrap_or_else(|e| panic!("{what} at δ {delta}: refused {e:?}"));
        right(&what, &body, delta, &mesh);
        let cuts = if h == 0.01 { 3 } else { 1 };
        assert_eq!(
            (got.cuts, got.rounds),
            (cuts, 1),
            "{what} at δ {delta}: the cuts and the rounds"
        );
    }
}

/// **The flat shoulder ring meshes at the same δs.** Uncut, three points
/// of its small rim lie outside the large rim's 9-gon, the loops cross and
/// the planar lane refuses `Triangulation`.
#[test]
fn a_flat_ring_whose_rims_cross_meshes_once_its_chords_are_cut() {
    let body = shoulder_ring();
    for delta in UNEQUAL {
        let got = meshed(&body, delta);
        let mesh = got
            .mesh
            .unwrap_or_else(|e| panic!("δ {delta}: refused {e:?}"));
        right("the shoulder ring", &body, delta, &mesh);
        assert_eq!(
            (got.cuts, got.rounds),
            (3, 1),
            "δ {delta}: the cuts and the rounds"
        );
    }
}

/// **A hole wholly inside a rim chord's lens is open once the chord is
/// cut.** Uncut, the hole's polygon lies outside the rim's octagon, and the
/// even-odd fill would mesh the hole as face. Cut, no triangle of the
/// plate covers the hole's centre, and the mesh is closed and wound (its
/// volume is not read at these δs, whose deficit bound exceeds the plate).
#[test]
fn a_hole_in_a_rim_chords_lens_is_open_once_the_chord_is_cut() {
    let (body, (cx, cy)) = disc_with_a_hole_in_a_lens();
    for delta in [1e9, 1.0, 0.1] {
        let got = meshed(&body, delta);
        let mesh = got
            .mesh
            .unwrap_or_else(|e| panic!("δ {delta}: refused {e:?}"));
        assert_eq!(
            crate::validate::check_mesh(&mesh),
            Ok(()),
            "δ {delta}: closed and wound"
        );
        let covering = mesh
            .patches
            .iter()
            .flat_map(|p| &p.triangles)
            .filter(|t| {
                let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
                let side = |p: geom_core::Point3<f64>, q: geom_core::Point3<f64>| {
                    (q.x - p.x) * (cy - p.y) - (q.y - p.y) * (cx - p.x)
                };
                let s = [side(a, b), side(b, c), side(c, a)];
                s.iter().all(|&x| x > 0.0) || s.iter().all(|&x| x < 0.0)
            })
            .count();
        assert_eq!(
            covering, 0,
            "δ {delta}: triangles covering the hole's centre"
        );
        assert_eq!(
            (got.cuts, got.rounds),
            (2, 1),
            "δ {delta}: the cuts and the rounds"
        );
    }
}

/// **No point is found on the faces that mesh right**: bodies where a
/// weaker read finds one (a point past a chord's line with its foot inside
/// the curve: a dovetail slot's corners, a cylinder's other rim within a
/// chord's span) take no cut at any δ read. A dovetail plate, plain and
/// with its slot's floor crowned either way; a pipe notched by a box; a
/// plain cylinder; a plate with a round hole.
#[test]
fn the_lens_finds_no_point_on_faces_that_mesh_right() {
    let dovetail = |crown: f64| {
        bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(3.0, 0.0), 0.0),
            (Point2::new(3.0, 1.0), 0.0),
            (Point2::new(1.7, 1.0), 0.0),
            (Point2::new(2.0, 0.5), crown),
            (Point2::new(1.0, 0.5), 0.0),
            (Point2::new(1.3, 1.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ])
    };
    let pipe = turned(&[(0.8, -2.0), (1.0, -2.0), (1.0, 2.0), (0.8, 2.0)]);
    let notch = topo::test_support::finished(
        "the notch",
        sweep::test_support::brick::<f64>((0.0, 3.0), (0.5, 3.0), (0.0, 3.0), Tol::witness()),
        Tol::witness(),
    );
    let notched = topo::subtract(&pipe, &notch, Tol::witness())
        .expect("the notch cuts")
        .body()
        .expect("a body")
        .body
        .clone();
    let square = ProfileLoop::polygon([
        Point2::new(-1.0, -1.0),
        Point2::new(1.0, -1.0),
        Point2::new(1.0, 1.0),
        Point2::new(-1.0, 1.0),
    ]);
    let bodies = [
        ("the dovetail plate", plate(vec![dovetail(0.0)], 1.0)),
        ("the dovetail crowned in", plate(vec![dovetail(0.1)], 1.0)),
        ("the dovetail crowned out", plate(vec![dovetail(-0.1)], 1.0)),
        ("the notched pipe", notched),
        (
            "the plain cylinder",
            turned(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        ),
        (
            "the plate with a hole",
            plate(vec![square, circle(0.2, 0.1, 0.5, -1.0)], 0.2),
        ),
    ];
    for (what, body) in &bodies {
        for delta in [1e9, 0.1, 0.03, 0.01] {
            let got = meshed(body, delta);
            let mesh = got
                .mesh
                .unwrap_or_else(|e| panic!("{what} at δ {delta}: refused {e:?}"));
            assert_eq!(
                crate::validate::check_mesh(&mesh),
                Ok(()),
                "{what} at δ {delta}: closed and wound"
            );
            assert_eq!(
                (got.cuts, got.rounds),
                (0, 0),
                "{what} at δ {delta}: the cuts and the rounds"
            );
        }
    }
}

/// **The budget refuses typed when it is spent**, through the real call
/// path: the frustum's cut takes one round, so a budget of none refuses
/// `ChordLensUncut` on its cone face and the large rim, and a budget of
/// one meshes; the lens disc's rounds, less one, refuse, and its rounds
/// mesh.
#[test]
fn the_lens_budget_refuses_typed_when_it_is_spent() {
    let with = |k: usize, body: &AtRestBody<f64>, delta: f64| {
        BUDGET.with(|b| b.set(Some(k)));
        let got = meshed(body, delta);
        BUDGET.with(|b| b.set(None));
        got
    };
    let body = frustum(0.01);
    match with(0, &body, UNEQUAL[0]).mesh {
        Err(TessellateError::ChordLensUncut { face, edge }) => {
            assert!(
                matches!(body.face_surface(face), Ok(geom::Surface::Cone { .. })),
                "the refusing face {face:?} is the cone"
            );
            assert!(
                body.edge_vertices(edge).is_some(),
                "the refusing edge {edge:?} is the body's"
            );
        }
        other => panic!("a budget of none: {:?}", other.map(|_| ())),
    }
    assert!(
        with(1, &body, UNEQUAL[0]).mesh.is_ok(),
        "a budget of one meshes"
    );
    let (disc, _) = disc_with_a_hole_in_a_lens();
    let rounds = meshed(&disc, 1e9).rounds;
    assert!(
        matches!(
            with(rounds - 1, &disc, 1e9).mesh,
            Err(TessellateError::ChordLensUncut { .. })
        ),
        "the disc's {rounds} rounds, less one, refuse"
    );
    assert!(
        with(rounds, &disc, 1e9).mesh.is_ok(),
        "the disc's {rounds} rounds mesh"
    );
}

/// **The read's side condition decides a point beyond the arc.** On the
/// unit disc plate's top face, one rim chord a quarter turn wide: the
/// point under the arc's middle at half the sagitta inside the arc stands
/// in the chord's lens; the point half the sagitta outside the arc, past
/// the chord and nearer its foot than the sagitta, meets every condition
/// but the face's side of the arc, and does not.
#[test]
fn a_point_beyond_the_arc_stands_in_no_lens() {
    let body = plate(vec![circle(0.0, 0.0, 1.0, 1.0)], 0.1);
    let routes = crate::tessellate::Routes::witness(&body);
    let faces = super::faces_read(&body, &routes).expect("the faces read");
    let (face, ek, forward, curve) = faces
        .iter()
        .find_map(|face| {
            face.walk.iter().find_map(|&(ek, forward)| {
                let curve = crate::boundary::edge_curve(&body, ek).expect("a certified edge");
                curve
                    .carrier()
                    .is_curved()
                    .then_some((face, ek, forward, curve))
            })
        })
        .expect("a face with a rim");
    let (t0, t1) = curve.params();
    let quarter = 0.25 * core::f64::consts::TAU;
    let ends = crate::chords::edge_ends(&body, ek).expect("the rim's ends");
    let carrier = curve.carrier();
    let chain = super::Chain::new(
        carrier,
        ends,
        vec![t0, t0 + quarter, t1],
        (carrier.eval(t0), carrier.eval(t1)),
    );
    let foot = carrier.eval(t0 + 0.5 * quarter);
    let centre = geom_core::Point3::new(0.0, 0.0, foot.z);
    let sag = super::sagitta(&chain, 0);
    assert!(
        (sag - (1.0 - (0.5 * quarter).cos())).abs() < 1e-15,
        "the quarter chord's sagitta {sag}"
    );
    let at = |r: f64| centre + (foot - centre) * r;
    let read = |p| {
        let t = super::foot_on(&chain, 0, p).expect("a foot inside the first chord");
        super::in_lens(face, &chain, 0, forward, p, t, sag)
    };
    assert!(
        read(at(1.0 - 0.5 * sag)),
        "the point inside the arc stands in the lens"
    );
    assert!(
        !read(at(1.0 + 0.5 * sag)),
        "the point beyond the arc stands in no lens"
    );
}

/// A square plate `2n × 2n`, 0.1 thick, with an `n × n` grid of holes of
/// radius 0.5 at the centres of its unit-2 cells.
fn perforated(n: u32) -> AtRestBody<f64> {
    let side = 2.0 * f64::from(n);
    let mut loops = vec![ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(side, 0.0),
        Point2::new(side, side),
        Point2::new(0.0, side),
    ])];
    for i in 0..n {
        for k in 0..n {
            let at = |c: u32| 2.0 * f64::from(c) + 1.0;
            loops.push(circle(at(i), at(k), 0.5, -1.0));
        }
    }
    plate(loops, 0.1)
}

/// **The lens read costs what its regions hold, not the face's points
/// times its chords.** A perforated plate of 1 and of 4 holes, at a
/// coarse and a fine δ: neither takes a cut, and the pairs read on the 4
/// holes are 4 times those on the 1 (every hole is read alike, and each
/// chord's region holds the points beside it alone). Read without the
/// regions, each of a plane face's points would be read against each of
/// its arcs: 16 times as many.
#[test]
fn the_lens_read_grows_with_the_holes_not_their_square() {
    for delta in [1e9, 0.1] {
        let [few, many] = [1, 2].map(|n| {
            let got = meshed(&perforated(n), delta);
            assert!(got.mesh.is_ok(), "{n}×{n} holes at δ {delta}: meshes");
            assert_eq!(
                (got.cuts, got.rounds),
                (0, 0),
                "{n}×{n} holes at δ {delta}: no cut"
            );
            got.read
        });
        assert!(few > 0, "δ {delta}: the one hole's chords are read");
        assert_eq!(
            many,
            4 * few,
            "δ {delta}: the pairs read on 4 holes against 1"
        );
    }
}
