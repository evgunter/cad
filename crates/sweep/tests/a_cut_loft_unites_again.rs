//! **A loft cut in two by a plane, and its halves united**
//! (`work/sectarms/a-loft-cut-in-two-does-not-unite-again.md`): both halves
//! build and their volumes add to the loft's; their union is the loft.
//! And a half against bricks that hold its cut face in one of theirs.
//!
//! What a cut takes from the loft and what the loft takes from the cut's tool
//! touch along the cut's edge alone, and their union is the two.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Point2, Tol};
use sweep::test_support::{ball_poled, brick, finished, lofted_cylinder, lofted_elbow, stacked_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The square barrel: squares of half-width 1, 1.2 and 1 at `z` 0, 1 and
/// 2, lofted at degree 2.
fn barrel(tol: Tol) -> AtRestBody<f64> {
    lofted(&[1.0, 1.2, 1.0], tol)
}

/// Squares of half-widths `widths` at `z` 0, 1 and on, lofted as one
/// polynomial span.
fn lofted(widths: &[f64], tol: Tol) -> AtRestBody<f64> {
    let sections: Vec<_> = widths
        .iter()
        .map(|&w| {
            let corner = |x: f64, y: f64| (Point2::new(w * x, w * y), 0.0);
            vec![profile::test_support::bulge_loop(vec![
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ])]
        })
        .collect();
    let heights: Vec<_> = (0u32..).map(f64::from).take(widths.len()).collect();
    let degree = widths.len() - 1;
    let built = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&heights),
        &sweep::LoftMatch::InOrder,
        degree,
        tol,
    );
    finished("the loft", built.unwrap().body.into_body(), tol)
}

/// Holds `body` to the volume `want`, a closed form: within the reading's
/// own pad, which is within the resolution asked for over its surface.
fn holds(body: &AtRestBody<f64>, want: f64, tol: Tol) {
    let resolution = topo::test_support::pinned_resolution(tol);
    let read = topo::mass_properties(body, tol, resolution)
        .unwrap()
        .enclosure;
    let asked = topo::test_support::pinned_len(tol) * read.surface_area;
    assert!(read.volume_pad <= asked, "{read:?} pads past {asked:e}");
    assert!(
        (read.volume - want).abs() <= read.volume_pad,
        "{want} for {read:?}"
    );
}

/// The volume of [`barrel`] below `z`: its half-width there is
/// `w = 1.2 − 0.2·(z − 1)²`, and its section's area `4w²`.
fn barrel_below(z: f64) -> f64 {
    let to = |s: f64| 1.44 * s - 0.16 * s.powi(3) + 0.008 * s.powi(5);
    4.0 * (to(z - 1.0) - to(-1.0))
}

fn built(r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the operation builds: {other:?}"),
    }
}

/// **The barrel against its own half, cut at `z = 1.3`**, each half: the
/// barrel united with it is the barrel, the barrel less it is the other
/// half, and it less the barrel is nothing. With the half first, its
/// corners land inside the barrel's spline seams, which are split there at
/// the parameter that placed them (`pieced_arc::OnEdgeAt`). *Red* where a
/// point on a spline edge has none: the half less the barrel refuses
/// `PointSplitCarrierUnsupported`.
///
/// The union with the half first, and both intersections, refuse where the
/// cut of the fates asks a spline wall's normal at a point alone
/// (`topo`'s `fate::normal_at`). Red where one builds: hold it to its volume
/// then.
#[test]
fn a_barrel_less_its_own_half_is_the_other_half() {
    let tol = Tol::witness();
    let whole = barrel(tol);
    let (volume, below) = (barrel_below(2.0), barrel_below(1.3));
    let far = (-5.0, 5.0);
    for (cutter, other) in [((1.3, 5.0), volume - below), ((-5.0, 1.3), below)] {
        let cutter = finished("the cutter", brick::<f64>(far, far, cutter, tol), tol);
        let half = built(topo::subtract(&whole, &cutter, tol));
        holds(&half, volume - other, tol);
        let united = built(topo::union(&whole, &half, tol));
        assert_eq!(united.faces().count(), 6);
        holds(&united, volume, tol);
        let rest = built(topo::subtract(&whole, &half, tol));
        assert_eq!(rest.faces().count(), 6);
        holds(&rest, other, tol);
        let none = topo::subtract(&half, &whole, tol);
        assert!(matches!(none, Ok(BooleanResult::Empty)), "{none:?}");
        for (name, refused) in [
            ("half first", topo::union(&half, &whole, tol)),
            ("in common", topo::intersect(&half, &whole, tol)),
            ("in common, turned", topo::intersect(&whole, &half, tol)),
        ] {
            assert!(
                matches!(refused, Err(BooleanError::CurvedBooleanUnsupported { .. })),
                "{name}: {refused:?}"
            );
        }
    }
}

/// **The halves of the barrel cut at `z = 0.6` hold its volume, and unite
/// to the barrel**, in either order: its volume and area, and its 6 faces,
/// 12 edges and 8 vertices. The walls of the two halves are left on one
/// record each, and the cut's edges between them go. Red where the merge
/// states such an edge in the kept wall's chart before it dissolves it: no
/// certifier derives an image in a spline's chart, so the union refuses
/// `OneRecordUncertified`.
#[test]
fn a_cut_barrels_halves_hold_its_volume_and_unite_to_it() {
    let tol = Tol::witness();
    let a = barrel(tol);
    let far = 5.0;
    let above = finished(
        "the half space",
        brick::<f64>((-far, far), (-far, far), (0.6, far), tol),
        tol,
    );
    let below = built(topo::subtract(&a, &above, tol));
    let top = built(topo::intersect(&a, &above, tol));
    let whole = barrel_below(2.0);
    holds(&a, whole, tol);
    holds(&below, barrel_below(0.6), tol);
    holds(&top, whole - barrel_below(0.6), tol);
    let area = |body: &AtRestBody<f64>| {
        let resolution = topo::test_support::pinned_resolution(tol);
        let read = topo::mass_properties(body, tol, resolution).unwrap();
        [read.enclosure.surface_area, read.enclosure.area_pad]
    };
    for (first, second) in [(&below, &top), (&top, &below)] {
        let united = built(topo::union(first, second, tol));
        holds(&united, whole, tol);
        let ([want, own], [got, pad]) = (area(&a), area(&united));
        assert!((got - want).abs() <= own + pad, "{got} for {want}");
        let cells = (
            united.faces().count(),
            united.edges().count(),
            united.vertices().count(),
        );
        assert_eq!(cells, (6, 12, 8));
    }
}

/// One of the three lofts cut below: its sections, each of four sides with
/// `bulge`, at `z` 0, 1 and 2, turned `turn` further at each.
struct Loft {
    widths: [f64; 3],
    turn: f64,
    bulge: f64,
}

/// Flat-sided sections, the walls curved along `z` alone.
const SQUARE: Loft = Loft {
    widths: [1.0, 1.2, 1.0],
    turn: 0.0,
    bulge: 0.0,
};

/// Sides bulged by a quarter turn's half: the sections are circles through
/// the square's corners.
const ROUND: Loft = Loft {
    widths: [1.0, 1.2, 1.0],
    turn: 0.0,
    bulge: 0.198_912_367_379_658,
};

/// A square turned as it rises, so no wall holds a plane or a level line's
/// direction.
const TURNED: Loft = Loft {
    widths: [1.0, 1.0, 1.0],
    turn: 0.2,
    bulge: 0.0,
};

impl Loft {
    fn body(&self, tol: Tol) -> AtRestBody<f64> {
        let sections: Vec<_> = (0u32..)
            .zip(self.widths)
            .map(|(i, w)| {
                let (sin, cos) = (self.turn * f64::from(i)).sin_cos();
                let corner = |x: f64, y: f64| {
                    let at = Point2::new(w * (x * cos - y * sin), w * (x * sin + y * cos));
                    (at, self.bulge)
                };
                vec![profile::test_support::bulge_loop(vec![
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ])]
            })
            .collect();
        let at = stacked_at(&[0.0, 1.0, 2.0]);
        let built = sweep::loft_body::<f64>(&sections, &at, &sweep::LoftMatch::InOrder, 2, tol);
        finished("the loft", built.unwrap().body.into_body(), tol)
    }
}

/// Past every loft here.
const FAR: f64 = 5.0;

/// A box, by its spans in `x`, `y` and `z`.
type Spans = [(f64, f64); 3];

const ALL: (f64, f64) = (-FAR, FAR);
const LEVEL: Spans = [ALL, ALL, (0.6, FAR)];
const UPRIGHT: Spans = [ALL, (0.13, FAR), ALL];
/// Out through one wall and the top, which it leaves inside each.
const NOTCH: Spans = [(0.5, FAR), (-0.2, 0.3), (0.6, FAR)];

fn block([x, y, z]: Spans, tol: Tol) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol), tol)
}

/// A body's volume and area, each with its pad.
fn measured(body: &AtRestBody<f64>, tol: Tol) -> [(f64, f64); 2] {
    let resolution = topo::test_support::pinned_resolution(tol);
    let read = topo::mass_properties(body, tol, resolution)
        .unwrap()
        .enclosure;
    [
        (read.volume, read.volume_pad),
        (read.surface_area, read.area_pad),
    ]
}

/// Holds `got` to `want`, each a reading with its pad, and `want`'s pad to a
/// hundredth of it.
fn agrees(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!(want.1 < 0.02 * want.0, "{what}: {want:?} says little");
    assert!(
        (got.0 - want.0).abs() <= got.1 + want.1,
        "{what}: {got:?} for {want:?}"
    );
}

/// The two pieces that `cut` leaves of `loft`.
fn pieces(loft: &AtRestBody<f64>, cut: Spans, tol: Tol) -> [AtRestBody<f64>; 2] {
    let tool = block(cut, tol);
    [
        built(topo::subtract(loft, &tool, tol)),
        built(topo::intersect(loft, &tool, tol)),
    ]
}

/// Holds that the pieces `cut` leaves of `loft` add to its volume and unite
/// to it, in either order: its volume and area, its 6 faces, 12 edges and 8
/// vertices, and a closed mesh.
fn unites_again(loft: &Loft, cut: Spans) {
    let tol = Tol::witness();
    let whole = loft.body(tol);
    let [volume, area] = measured(&whole, tol);
    let [rest, piece] = pieces(&whole, cut, tol);
    let [(v, pad), (w, pad_piece)] = [&rest, &piece].map(|body| measured(body, tol)[0]);
    agrees((v + w, pad + pad_piece), volume, "the pieces' volumes");
    for (order, first, second) in [
        ("piece last", &rest, &piece),
        ("piece first", &piece, &rest),
    ] {
        let united = built(topo::union(first, second, tol));
        let got = measured(&united, tol);
        agrees(got[0], volume, order);
        agrees(got[1], area, order);
        let cells = (
            united.faces().count(),
            united.edges().count(),
            united.vertices().count(),
        );
        assert_eq!(cells, (6, 12, 8), "{order}");
        let mesh = mesh::tessellate(&united, 1e-2, tol).unwrap();
        mesh::validate::check_mesh(&mesh).unwrap();
    }
}

/// **A loft's pieces unite to the loft**, one row for each loft and cut
/// ([`unites_again`]). The square loft's level cut is
/// [`a_cut_barrels_halves_hold_its_volume_and_unite_to_it`]'s.
#[test]
fn a_square_loft_cut_upright_unites_again() {
    unites_again(&SQUARE, UPRIGHT);
}

#[test]
fn a_square_loft_and_its_notch_unite_again() {
    unites_again(&SQUARE, NOTCH);
}

#[test]
fn a_round_loft_cut_level_unites_again() {
    unites_again(&ROUND, LEVEL);
}

#[test]
fn a_round_loft_cut_upright_unites_again() {
    unites_again(&ROUND, UPRIGHT);
}

#[test]
fn a_round_loft_and_its_notch_unite_again() {
    unites_again(&ROUND, NOTCH);
}

#[test]
fn a_turned_loft_cut_level_unites_again() {
    unites_again(&TURNED, LEVEL);
}

#[test]
fn a_turned_loft_cut_upright_unites_again() {
    unites_again(&TURNED, UPRIGHT);
}

#[test]
fn a_turned_loft_and_its_notch_unite_again() {
    unites_again(&TURNED, NOTCH);
}

/// Holds that `a` less `b`, and `b` less `a`, unite to the two, in either
/// order: two solids, and the two volumes. They touch along the edge where
/// the two boundaries cross, which lies on a spline wall of `a`.
///
/// Red where the result gate asks of such an edge the proof that no sheet
/// beside it crosses another: it is made on the image of the edge in the
/// wall, and an image fitted to a cut has no enclosure to make it on.
fn what_each_leaves_of_the_other_unites(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    let left = [(a, b), (b, a)].map(|(x, y)| built(topo::subtract(x, y, tol)));
    let [(v, pad), (w, other)] = left.each_ref().map(|body| measured(body, tol)[0]);
    let [first, second] = &left;
    for (order, x, y) in [("a first", first, second), ("b first", second, first)] {
        let both = built(topo::union(x, y, tol));
        assert_eq!(both.solids().count(), 2, "{order}");
        agrees(measured(&both, tol)[0], (v + w, pad + other), order);
    }
    v + w
}

/// The blocks that `cut` parts a loft from: the one it holds, and the other
/// side of its plane at `at`, which bounds `axis`.
fn sides(cut: Spans, axis: usize, at: f64) -> [Spans; 2] {
    let mut far = cut;
    far[axis] = (-FAR, at);
    [cut, far]
}

/// **The barrel's lower half stands in the pocket that the barrel leaves in
/// a block**, and the two are the halves' closed forms: the barrel below
/// `z = 0.6`, and the block above it less the barrel's upper half.
#[test]
fn a_barrel_and_a_block_less_each_other_unite_to_the_two() {
    let tol = Tol::witness();
    let block = block([(-2.0, 2.0), (-2.0, 2.0), (0.6, 3.0)], tol);
    let got = what_each_leaves_of_the_other_unites(&barrel(tol), &block);
    let want = barrel_below(0.6) + 16.0 * 2.4 - (barrel_below(2.0) - barrel_below(0.6));
    assert!((got - want).abs() < 1e-4 * want, "{got} for {want}");
}

/// **So do a round loft and a turned one**, each cut level and upright, with
/// the block on either side of the cut.
#[test]
fn a_loft_and_a_block_less_each_other_unite_to_the_two() {
    let tol = Tol::witness();
    for loft in [&ROUND, &TURNED] {
        let whole = loft.body(tol);
        for spans in [sides(LEVEL, 2, 0.6), sides(UPRIGHT, 1, 0.13)].concat() {
            what_each_leaves_of_the_other_unites(&whole, &block(spans, tol));
        }
    }
}

/// **So do a lofted cylinder and a block or a ball, and a lofted elbow and a
/// block.**
#[test]
fn a_lofted_body_and_its_partner_less_each_other_unite_to_the_two() {
    let tol = Tol::witness();
    let cylinder = finished("the cylinder", lofted_cylinder(2.0, tol), tol);
    let elbow = finished("the elbow", lofted_elbow(tol), tol);
    let ball = ball_poled(
        1.25,
        geom_core::Vec3::new(0.0, 0.0, 2.0),
        geom_core::Vec3::unit_z(),
        tol,
    );
    let ball = finished("the ball", ball, tol);
    for (a, b) in [
        (&cylinder, &block(LEVEL, tol)),
        (&cylinder, &ball),
        (&elbow, &block([ALL, ALL, (0.7, FAR)], tol)),
    ] {
        what_each_leaves_of_the_other_unites(a, b);
    }
}

/// **A reunited loft is an operand like the loft it was**: cut level at
/// another height, and united with a block across a wall, it answers the
/// volume and area that the uncut loft does.
fn is_an_operand_again(loft: &Loft, cut: Spans) {
    let tol = Tol::witness();
    let whole = loft.body(tol);
    let [rest, piece] = pieces(&whole, cut, tol);
    let united = built(topo::union(&rest, &piece, tol));
    let above = block([ALL, ALL, (1.3, FAR)], tol);
    let across = block([(0.2, 2.0), (-0.3, 0.4), (0.3, 0.9)], tol);
    let less = |body| built(topo::subtract(body, &above, tol));
    let with = |body| built(topo::union(body, &across, tol));
    for (what, got, want) in [
        ("cut again", less(&united), less(&whole)),
        ("with a block", with(&united), with(&whole)),
    ] {
        let (got, want) = (measured(&got, tol), measured(&want, tol));
        agrees(got[0], want[0], what);
        agrees(got[1], want[1], what);
    }
}

#[test]
fn a_reunited_square_loft_is_an_operand_again() {
    is_an_operand_again(&SQUARE, LEVEL);
}

#[test]
fn a_reunited_turned_loft_is_an_operand_again() {
    is_an_operand_again(&TURNED, NOTCH);
}

/// **A half of the barrel cut at `y = 0.13`, against bricks holding its cut
/// face inside a face of their own.** Two of its cut edges are splines lying
/// in that plane. United with the brick across the plane it holds both
/// volumes. Less that brick, and in common with the one on its own side, it
/// is itself: the cut edges are drawn on the brick's face, their images
/// there derived from the splines and bounded over each span. Red against
/// an edge door that derives no image of a spline: the first three
/// operations refuse `Euler(DescriptionUncertified)`, and the union with
/// the brick that holds the half refuses `OneRecordUncertified`.
#[test]
fn a_cut_half_against_a_brick_flush_with_its_cut() {
    let tol = Tol::witness();
    let far = 5.0;
    let across = |y| {
        let b = brick::<f64>((-far, far), y, (-far, far), tol);
        finished("a brick", b, tol)
    };
    let (own, other) = (across((-far, 0.13)), across((0.13, far)));
    let half = built(topo::intersect(&barrel(tol), &own, tol));
    // Half the barrel, and the slab `0 ≤ y ≤ 0.13` of it, `0.26·∫w dz`.
    let in_half = 0.5 * barrel_below(2.0) + 0.26 * (2.4 - 0.4 / 3.0);
    holds(&half, in_half, tol);
    let united = built(topo::union(&half, &other, tol));
    holds(&united, 4.87 * 100.0 + in_half, tol);
    for itself in [
        topo::subtract(&half, &other, tol),
        topo::intersect(&half, &own, tol),
    ] {
        holds(&built(itself), in_half, tol);
    }
    // The brick on the half's own side holds it, and is the union: the two
    // coplanar faces merge, their spline edges restated on the plane.
    let held = built(topo::union(&half, &own, tol));
    holds(&held, 5.13 * 100.0, tol);
}

/// **A point on a wall's carrier, off the wall, is not on the wall.** The
/// barrel's half above `z = 0.6` keeps the barrel's walls' charts, trimmed
/// at the cut, so the barrel's own points below the cut lie on them, and
/// are outside the half. Within the band of the cut's edge they are on it,
/// and in the band's gap refuse. Red where a ray's start on a wall's
/// carrier refuses it with the trim unasked, where the boundary pass
/// refuses a point in band of the carrier so, and where a point near the
/// wall's edge is read clear of the wall.
#[test]
fn a_point_on_a_cut_walls_carrier_reads_by_the_wall() {
    use topo::SolidContainment::{In, OnBoundary, Out};
    let tol = Tol::witness();
    let far = 5.0;
    let above = finished(
        "the half space",
        brick::<f64>((-far, far), (-far, far), (0.6, far), tol),
        tol,
    );
    let top = built(topo::intersect(&barrel(tol), &above, tol));
    let band = geom_core::Band::linear(tol).unwrap();
    let eps = band.zero();
    // The barrel's point at `(x, y)` of its half-width at `z`, moved out by
    // `out`.
    let at = |x: f64, y: f64, z: f64, out: f64| {
        let w = 1.2 - 0.2 * (z - 1.0) * (z - 1.0);
        geom_core::Point3::new(x * w, y * w + out, z)
    };
    let is = |q, want, what: &str| {
        let got = topo::point_in_solid(&top, q, band, tol);
        assert!(matches!(got, Ok(got) if got == want), "{what}: {got:?}");
    };
    // The barrel's lower corner and its lower rim's middle, where every ray
    // of the schedule grazes the walls' carriers; and a point beside the
    // carrier by less than the band and in the band's gap.
    is(at(1.0, 1.0, 0.0, 0.0), Out, "the lower corner");
    is(at(0.0, 1.0, 0.0, 0.0), Out, "the lower rim");
    is(at(0.3, 1.0, 0.2, 0.5 * eps), Out, "within the band");
    is(at(0.3, 1.0, 0.2, -5.0 * eps), Out, "in the band's gap");
    // Beside the cut a point is as near the wall as it is to the edge.
    for below in [-0.5, 0.0, 0.5] {
        let q = at(0.3, 1.0, 0.6 - below * eps, 0.0);
        is(q, OnBoundary, &format!("{below} eps below the cut"));
    }
    for below in [1.0, 3.0] {
        let q = at(0.3, 1.0, 0.6 - below * eps, 0.0);
        let got = topo::point_in_solid(&top, q, band, tol);
        assert!(got.is_err(), "{below} eps below the cut: {got:?}");
    }
    is(at(0.3, 1.0, 1.4, 0.0), OnBoundary, "on the wall");
    // Over the wall in the band's gap, no ray is let answer for it.
    for out in [-7.0, -3.0, 3.0, 7.0] {
        let got = topo::point_in_solid(&top, at(0.3, 1.0, 1.4, out * eps), band, tol);
        assert!(got.is_err(), "{out} eps off the wall: {got:?}");
    }
    is(at(0.3, 0.5, 1.4, 0.0), In, "inside");
}

/// **A ray that touches a cut wall's carrier past the cut still crosses the
/// wall**: a loft whose walls wave as a cubic, cut above the first wave and
/// laid so that the first ray of the schedule touches a wall's carrier at
/// that wave, comes in through the wall and goes out by the end. The
/// stretch at the touch holds no point of the face, and the crossing the
/// door found past it does. Red where that crossing goes with the stretch:
/// the ray then only goes out, and a point well outside reads inside.
#[test]
fn a_ray_touching_a_cut_walls_carrier_counts_the_wall_it_crosses() {
    use geom_core::{Affine3, Point3, Vec3};
    let tol = Tol::witness();
    let far = 5.0;
    let above = finished(
        "the half space",
        brick::<f64>((-far, far), (-far, far), (2.0, far), tol),
        tol,
    );
    let waved = lofted(&[0.9, 1.1, 0.9, 1.1], tol);
    let top = built(topo::intersect(&waved, &above, tol));
    // The half-width at `1.5 + s`, and the line touching it at `s = −0.6`,
    // which is out past it up to `s = 1.2` and in past that.
    let k = 0.1 / 0.75;
    let half_width = |s: f64| 1.0 + k * (s.powi(3) - 1.75 * s);
    let slope = k * (3.0 * 0.36 - 1.75);
    let on_line = |s: f64| half_width(-0.6) + slope * (s + 0.6);
    assert!((on_line(1.2) - half_width(1.2)).abs() < 1e-14);
    // That line to `z`, and `z` to `x`.
    let origin = Point3::origin();
    let up = Affine3::rotation_about_axis(origin, Vec3::unit_x(), slope.atan());
    let diagonal = Vec3::new(1.0, 1.0, 1.0);
    let lay = Affine3::rotation_about_axis(origin, diagonal, core::f64::consts::TAU / 3.0) * up;
    let laid = topo::transform_rigid(&top, &geom_core::test_support::rigid(&lay, tol)).unwrap();
    let laid = finished("the laid end", laid, tol);
    let band = geom_core::Band::linear(tol).unwrap();
    for (s, x) in [(-1.0, 0.2), (-1.3, -0.4)] {
        let q = lay.transform_point(Point3::new(x, on_line(s), 1.5 + s));
        let got = topo::point_in_solid(&laid, q, band, tol);
        assert!(
            matches!(got, Ok(topo::SolidContainment::Out)),
            "from {s} at {x}: {got:?}"
        );
    }
}

/// The volume below `z` of the round loft of radii 1, 1.4, 1, 1.4 and 1 at
/// `z` 0 to 4, of degree 2, over `π`. Its stations are evenly spaced along
/// every rail, so its `z` is linear in the parameter, its knots stand at
/// `z = 1.5` and `2.5`, and its radius is the one quadratic spline through
/// the stations: `1 + 0.96 z − 0.56 z²` up to the first knot,
/// `1 + 0.72 (z − 2)²` between the two, and the mirror of the first past
/// the second.
fn round_below(z: f64) -> f64 {
    // `∫₀ˣ (1 + b s + c s²)² ds`.
    let squared = |b: f64, c: f64, x: f64| {
        x * (1.0 + x * (b + x * ((b * b + 2.0 * c) / 3.0 + x * (b * c / 2.0 + x * (c * c / 5.0)))))
    };
    let (end, waist) = (|x| squared(0.96, -0.56, x), |x| squared(0.0, 0.72, x));
    if z <= 1.5 {
        end(z)
    } else if z <= 2.5 {
        end(1.5) + waist(z - 2.0) + waist(0.5)
    } else {
        2.0 * (end(1.5) + waist(0.5)) - end(4.0 - z)
    }
}

/// **A round loft cut level on a knot of its own walls holds each half's
/// integral**, to the width asked for: on either of its two knots, a float
/// and a rounding beside one, and between them. A cut on a knot has edges
/// that run along it to within their rounding. The closed form is
/// [`round_below`]'s. The half that ends on the knot, cut again at
/// `z = 1.4`, holds the slab between.
///
/// *Breaks if* a trim edge along a knot is bounded over its whole column:
/// each half cut on a knot then reads its volume to about itself, and the
/// slab, whose volume is 0.46, to 3.6.
#[test]
fn a_round_loft_cut_on_its_walls_knots_holds_its_halves() {
    let tol = Tol::witness();
    let pi = core::f64::consts::PI;
    let sections: Vec<_> = [1.0, 1.4, 1.0, 1.4, 1.0]
        .into_iter()
        .map(|r: f64| {
            let arcs = vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)];
            vec![profile::test_support::bulge_loop(arcs)]
        })
        .collect();
    let at = stacked_at(&[0.0, 1.0, 2.0, 3.0, 4.0]);
    let loft = sweep::loft_body::<f64>(&sections, &at, &sweep::LoftMatch::InOrder, 2, tol).unwrap();
    let loft = finished("the loft", loft.body.into_body(), tol);
    let whole = round_below(4.0);
    holds(&loft, pi * whole, tol);
    let far = 5.0;
    let above = |z: f64| {
        let block = brick::<f64>((-far, far), (-far, far), (z, far), tol);
        finished("the half space", block, tol)
    };
    let below = |z: f64| {
        let body = built(topo::subtract(&loft, &above(z), tol));
        holds(&body, pi * round_below(z), tol);
        body
    };
    let over = |z: f64| {
        let body = built(topo::intersect(&loft, &above(z), tol));
        holds(&body, pi * (whole - round_below(z)), tol);
    };
    // On each knot both halves, and beside one the half that ends past it.
    let half = below(1.5);
    over(1.5);
    below(2.5);
    over(2.5);
    below(1.5f64.next_up());
    over(1.5f64.next_down());
    below(2.5 + 1e-14);
    over(2.0);
    let slab = built(topo::intersect(&half, &above(1.4), tol));
    holds(&slab, pi * (round_below(1.5) - round_below(1.4)), tol);
}
