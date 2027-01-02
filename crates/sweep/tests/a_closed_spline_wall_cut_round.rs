//! **A closed spline wall cut all the way round.** The section of a plane
//! that clears the wall's rims goes once round it and is one loop, whatever
//! faces the wall is cut into and wherever its seam stands. Each row cuts one
//! solid by a level plane and a tilted one, through the split and through the
//! Boolean, and reads what is left against a closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::ChartAxis;
use geom_core::{Point2, Point3, Tol, Vec3};
use mesh::validate::{check_mesh, check_volume};
use topo::test_support::{
    barrel, barrel_section, barrel_solid, barrel_solid_one_face, barrel_solid_split_on_the_seam,
    finished, round_barrel, split_plane, straight_barrel, volume_at,
};
use topo::{AtRestBody, Body, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// One solid inside a closed wall, and the area of the wall's section where
/// its scale is 1.
struct Walled {
    body: AtRestBody<f64>,
    section: f64,
    bulged: bool,
}

impl Walled {
    fn new(body: Body<f64>, section: f64, bulged: bool) -> Self {
        let body = finished("the wall's solid", body, tol());
        Self {
            body,
            section,
            bulged,
        }
    }

    /// The volume below `z = h`: the section times the integral of its scale
    /// squared, the scale `1 + 0.6 z(1 − z)` on a bulging wall.
    fn below(&self, h: f64) -> f64 {
        let bulge = 1.2 * (h.powi(2) / 2.0 - h.powi(3) / 3.0)
            + 0.36 * (h.powi(3) / 3.0 - h.powi(4) / 2.0 + h.powi(5) / 5.0);
        self.section * (h + if self.bulged { bulge } else { 0.0 })
    }
}

/// `body` holds `want`, read to a litre or better (the brick beside a
/// wall has 160 m² to read), and its mesh is closed and holds it too.
fn holds(what: &str, body: &AtRestBody<f64>, want: f64) {
    let read = volume_at(what, body, tol(), 1e-5);
    let off = (read.volume - want).abs();
    assert!(
        off <= read.volume_pad + 1e-13 && read.volume_pad < 1e-3,
        "{what}: {} to {:e}, not {want}",
        read.volume,
        read.volume_pad
    );
    let delta = 2e-2;
    let mesh =
        mesh::tessellate(body, delta, tol()).unwrap_or_else(|e| panic!("{what} meshes: {e:?}"));
    check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}'s mesh is closed: {e:?}"));
    check_volume(&mesh, read.volume, read.surface_area, delta)
        .unwrap_or_else(|e| panic!("{what}'s mesh holds it: {e:?}"));
}

/// The planes `z = h + a·x + b·y` that clear both rims, each with the volume
/// below it. The wall is its own image in `(−x, −y, z)`, so a straight one's
/// share below a tilted plane is its level cut's; and in `(−x, −y, 1 − z)`,
/// so any plane through its middle halves it.
fn planes(wall: &Walled) -> Vec<([f64; 3], f64)> {
    let whole = wall.below(1.0);
    let mut out = vec![
        ([0.3, 0.0, 0.0], wall.below(0.3)),
        ([0.5, 0.2, 0.11], 0.5 * whole),
    ];
    if !wall.bulged {
        out.push(([0.4, 0.17, 0.23], wall.below(0.4)));
    }
    out
}

/// **The split leaves the two shares of every plane.**
fn splits(wall: &Walled) {
    let whole = wall.below(1.0);
    for ([h, a, b], below) in planes(wall) {
        let what = format!("z = {h} + {a} x + {b} y");
        let plane = split_plane(Point3::new(0.0, 0.0, h), Vec3::new(-a, -b, 1.0), tol());
        let split = topo::split(&wall.body, &plane, tol())
            .unwrap_or_else(|e| panic!("{what} splits: {e:?}"));
        let (up, down) = (split.above.body().unwrap(), split.below.body().unwrap());
        holds(&format!("above {what}"), up, whole - below);
        holds(&format!("below {what}"), down, below);
    }
}

/// The part of the brick `|x|, |y| < 3`, `z < 3` above the plane
/// `z = h + a·x`.
fn half_space(h: f64, a: f64) -> Body<f64> {
    let plane = sweep::test_support::sketch_from_axes(
        Point3::new(0.0, 3.0, 0.0),
        Vec3::unit_x(),
        Vec3::unit_z(),
        tol(),
    );
    let corners = [
        (-3.0, h - 3.0 * a),
        (3.0, h + 3.0 * a),
        (3.0, 3.0),
        (-3.0, 3.0),
    ];
    let corners = corners.map(|(x, z)| (Point2::new(x, z), 0.0)).to_vec();
    sweep::test_support::prism_on(plane, corners, 6.0, tol())
}

/// **A half space leaves its share by every operation**, level and tilted.
fn half_spaces(wall: &Walled) {
    let whole = wall.below(1.0);
    for (h, a, below) in [(0.3, 0.0, wall.below(0.3)), (0.5, 0.2, 0.5 * whole)] {
        let what = format!("z > {h} + {a} x");
        let partner = finished(&what, half_space(h, a), tol());
        let (wall, block) = (&wall.body, 36.0 * (3.0 - h));
        type Op = fn(
            &AtRestBody<f64>,
            &AtRestBody<f64>,
            Tol,
        ) -> Result<BooleanResult<f64>, topo::BooleanError>;
        let rows: [(&str, Op, _, _, f64); 4] = [
            ("A less B", topo::subtract, wall, &partner, below),
            (
                "B less A",
                topo::subtract,
                &partner,
                wall,
                block - (whole - below),
            ),
            ("A and B", topo::intersect, wall, &partner, whole - below),
            ("A or B", topo::union, wall, &partner, block + below),
        ];
        for (name, op, a, b, want) in rows {
            let what = format!("{name}, {what}");
            match op(a, b, tol()) {
                Ok(BooleanResult::Body(built)) => holds(&what, &built.body, want),
                other => panic!("{what} builds: {other:?}"),
            }
        }
    }
}

/// **A slab taken out leaves two pieces, and kept is the middle.**
fn slab(wall: &Walled) {
    let (lo, hi) = (0.35, 0.6);
    let partner = sweep::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (lo, hi), tol());
    let partner = finished("the slab", partner, tol());
    let middle = wall.below(hi) - wall.below(lo);
    for (what, got, want) in [
        (
            "less a slab",
            topo::subtract(&wall.body, &partner, tol()),
            wall.below(1.0) - middle,
        ),
        (
            "the slab's share",
            topo::intersect(&wall.body, &partner, tol()),
            middle,
        ),
    ] {
        match got {
            Ok(BooleanResult::Body(built)) => holds(what, &built.body, want),
            other => panic!("{what} builds: {other:?}"),
        }
    }
}

/// A 16-sided wall that bulges, one face, its seam an edge.
fn one_face() -> Walled {
    let body = barrel_solid_one_face(&barrel(1.0, 0.0), ChartAxis::U, false, tol()).unwrap();
    Walled::new(body, barrel_section(), true)
}

/// The same on a rational net, round.
fn one_round_face() -> Walled {
    let body = barrel_solid_one_face(&round_barrel(false), ChartAxis::U, false, tol()).unwrap();
    Walled::new(body, std::f64::consts::PI, true)
}

/// A straight wall of two faces, its seam inside one of them.
fn two_faces() -> Walled {
    let body = barrel_solid(&straight_barrel(), (0.2, 0.7), tol());
    Walled::new(body, barrel_section(), false)
}

/// The same on a rational net, round.
fn two_round_faces() -> Walled {
    let wall = round_barrel(true);
    let body = barrel_solid_split_on_the_seam(&wall, ChartAxis::U, (0.2, 0.7), tol());
    Walled::new(body, std::f64::consts::PI, false)
}

/// A straight wall of two faces that meet on its seam.
fn two_faces_on_the_seam() -> Walled {
    let body = barrel_solid(&straight_barrel(), (0.0, 0.45), tol());
    Walled::new(body, barrel_section(), false)
}

#[test]
fn a_wall_of_one_face_is_split_round() {
    splits(&one_face());
}

#[test]
fn a_round_wall_of_one_face_is_split_round() {
    splits(&one_round_face());
}

#[test]
fn a_wall_of_two_faces_is_split_round() {
    splits(&two_faces());
}

#[test]
fn a_round_wall_of_two_faces_is_split_round() {
    splits(&two_round_faces());
}

#[test]
fn a_wall_of_two_faces_that_meet_on_its_seam_is_split_round() {
    splits(&two_faces_on_the_seam());
}

#[test]
fn a_wall_of_one_face_meets_a_half_space() {
    half_spaces(&one_face());
}

#[test]
fn a_round_wall_of_one_face_meets_a_half_space() {
    half_spaces(&one_round_face());
}

#[test]
fn a_wall_of_two_faces_meets_a_half_space() {
    half_spaces(&two_faces());
}

#[test]
fn a_round_wall_of_two_faces_meets_a_half_space() {
    half_spaces(&two_round_faces());
}

#[test]
fn a_wall_of_two_faces_that_meet_on_its_seam_meets_a_half_space() {
    half_spaces(&two_faces_on_the_seam());
}

/// **A round wall parted on its seam is halved by a half space**: its two
/// edges stand half a turn apart, one on the seam.
#[test]
fn a_round_wall_parted_on_its_seam_is_halved_by_a_half_space() {
    let body = barrel_solid(&round_barrel(true), (0.0, 0.5), tol());
    let wall = Walled::new(body, std::f64::consts::PI, false);
    let partner = finished("the half space", half_space(0.5, 0.0), tol());
    match topo::subtract(&wall.body, &partner, tol()) {
        Ok(BooleanResult::Body(built)) => holds("the half", &built.body, wall.below(0.5)),
        other => panic!("the half builds: {other:?}"),
    }
}

#[test]
fn a_wall_of_one_face_loses_a_slab() {
    slab(&one_face());
}

#[test]
fn a_round_wall_of_two_faces_loses_a_slab() {
    slab(&two_round_faces());
}

/// **A ring that meets no edge is not read as no cut.** An upright plane
/// slices the belly of a wall in two faces, across the seam that lies inside
/// one of them: the split refuses the loop inside the face, and the Boolean
/// builds nothing.
#[test]
fn a_ring_across_the_seam_that_meets_no_edge_refuses() {
    let wall = finished(
        "the barrel",
        barrel_solid(&barrel(1.0, 0.0), (0.3, 0.7), tol()),
        tol(),
    );
    let plane = split_plane(Point3::new(1.08, 0.0, 0.5), Vec3::unit_x(), tol());
    let cut = topo::split(&wall, &plane, tol()).map(|_| ());
    assert!(
        format!("{cut:?}").contains("InnerLoop"),
        "the split: {cut:?}"
    );
    let block = sweep::test_support::brick::<f64>((1.08, 3.0), (-3.0, 3.0), (-1.0, 2.0), tol());
    let block = finished("the block", block, tol());
    let less = topo::subtract(&wall, &block, tol());
    assert!(less.is_err(), "the Boolean: {less:?}");
}

/// Probe only.
#[test]
fn zz_probe_parted_at_half_a_turn() {
    for straight in [true, false] {
        for cuts in [(0.0, 0.5), (0.0, 0.25), (0.0, 0.625)] {
            let body = barrel_solid(&round_barrel(straight), cuts, tol());
            let wall = finished("w", body, tol());
            for h in [0.5, 0.3, 0.41] {
                let partner = finished("h", half_space(h, 0.0), tol());
                match topo::subtract(&wall, &partner, tol()) {
                    Ok(BooleanResult::Body(b)) => println!("PROBE straight {straight} {cuts:?} z {h}: mesh {:?}", mesh::tessellate(&b.body, 2e-2, tol()).map(|_| ()).err()),
                    other => println!("PROBE straight {straight} {cuts:?} z {h}: {}", format!("{other:?}").chars().take(400).collect::<String>()),
                }
            }
        }
    }
    panic!("probe");
}
