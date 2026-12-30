//! Rows of the lever that a line's wedges are read at ([`sheet_reach`]): how
//! far a planar face runs from the line, and not how long the line is.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, plant_disc_face, prism_ops,
};

pub(super) fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// Two plates with outlines `first` and `second` in `(y, z)`, 0.5 thick, on
/// the two sides of `x = 0`; the second leans into the first by `lean` zeros
/// of the band per unit of `y`, and is made ahead of it where `swapped`.
pub(super) fn plates(
    first: &[(f64, f64)],
    second: &[(f64, f64)],
    lean: f64,
    swapped: bool,
) -> Body<f64> {
    let slope = lean * band().zero();
    let mut body = Body::<f64>::new();
    let mut sides = [(first, (-0.5, 0.0), 0.0), (second, (0.0, 0.5), slope)];
    if swapped {
        sides.reverse();
    }
    for (outline, xs, slope) in sides {
        let mut plate = grown(outline, xs, |y, z, x| Point3::new(x - slope * y, y, z));
        describe_as_intersections(&mut plate, Tol::witness());
        crate::instance::graft_disjoint(&mut body, &plate).unwrap();
    }
    body
}

/// A prism over `outline`, from one of `along` to the other.
fn grown(
    outline: &[(f64, f64)],
    along: (f64, f64),
    at: impl Fn(f64, f64, f64) -> Point3<f64>,
) -> Body<f64> {
    let mut prism = Body::<f64>::new();
    let tol = Tol::witness();
    prism_ops(&mut prism, outline, along, at, FaceGeometry::Certified, tol);
    prism
}

/// The outline from `before` ahead of the seam to `run` past it, `height` up.
fn upright(before: f64, run: f64, height: f64) -> Vec<(f64, f64)> {
    vec![(-before, 0.0), (run, 0.0), (run, height), (-before, height)]
}

/// The line edges of `body` up the seam, `x = y = 0`.
fn up_the_seam(geo: &Geo<f64>) -> Vec<&EdgeGeo<f64>> {
    let on = |p: Point3<f64>| p.x.abs() < 1e-12 && p.y.abs() < 1e-12;
    let edges = geo.edges.iter();
    edges.filter(|e| on(e.p0) && on(e.p1)).collect()
}

/// What a line reading says of two materials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Says {
    Rest,
    Crossing,
    InBand,
}

/// Pass 5's reading of the two plates' edges up the seam.
pub(super) fn edges_say(body: &Body<f64>) -> Says {
    let geo = snapshot(body);
    let edges = up_the_seam(&geo);
    let [a, b] = edges[..] else {
        panic!("two edges: {}", edges.len())
    };
    match ee_overlap_sides(body, (a, b), ee_overlap_span(a, b), band()) {
        None => Says::Rest,
        Some(ValidationError::CoincidentWedgesOverlap { .. }) => Says::Crossing,
        Some(ValidationError::CoincidentWedgesOverlapUndecided { .. }) => Says::InBand,
        Some(other) => panic!("no reading of two wedges: {other:?}"),
    }
}

/// Pass 4's reading of the second plate's edge up the seam, inside the first
/// plate's side.
fn edge_in_side_says(body: &Body<f64>) -> Says {
    let geo = snapshot(body);
    let edges = up_the_seam(&geo);
    let [edge] = edges[..] else {
        panic!("one edge: {}", edges.len())
    };
    let mut faces = geo.faces.iter().filter(|f| {
        let on_side = |p: &Point3<f64>| p.x.abs() < 1e-12;
        f.normal.x > 0.5 && f.boundary.iter().all(|v| on_side(&geo.vmap[v]))
    });
    let side = faces.find(|f| ![edge.f_plus, edge.f_minus].contains(&f.key));
    let p = edge.p0 + edge.dir.get() * (edge.len / 2.0);
    said(edge_in_face_sides(body, edge, side.unwrap().key, p, band()))
}

fn said(sides: TouchSides) -> Says {
    match sides {
        TouchSides::Rest(_) => Says::Rest,
        TouchSides::Crossing => Says::Crossing,
        TouchSides::Unread(TouchUnread::InBand) => Says::InBand,
        unread => panic!("no reading of a wedge in a face: {unread:?}"),
    }
}

/// **Two plates side by side are read by how deep one leans into the other
/// over the run they share**, the narrower one's, on a tall seam and on a
/// short one, by pass 5 on an edge of both and by pass 4 inside a side. A gap
/// between them is a rest however wide, in the band's reach too. Red where the
/// angle is weighed over the seam, or over the wider plate's run, or where an
/// undecided gap refuses.
#[test]
fn a_lean_is_weighed_over_the_narrower_faces_run() {
    for (height, runs) in [
        (20.0, [0.5, 0.5]),
        (20.0, [0.5, 5.0]),
        (20.0, [5.0, 0.5]),
        (1.0, [1e-3, 1e-3]),
        (1.0, [1.5, 1.0]),
        (1.0, [1.0, 1.5]),
        (0.02, [2.0, 2.0]),
        (0.02, [0.02, 2.0]),
        (0.02, [2.0, 0.02]),
    ] {
        let [first, second] = runs;
        let run = f64::min(first, second);
        for (deep, says) in [
            (-1e3, Says::Rest),
            (-11.0, Says::Rest),
            (-9.6, Says::Rest),
            (-5.0, Says::Rest),
            (-1.2, Says::Rest),
            (-0.9, Says::Rest),
            (0.0, Says::Rest),
            (0.1, Says::Rest),
            (0.24, Says::Rest),
            (0.9, Says::Rest),
            (1.5, Says::InBand),
            (9.0, Says::InBand),
            (11.0, Says::Crossing),
            (1e3, Says::Crossing),
        ] {
            for swapped in [false, true] {
                let pose = format!("{height} tall, {runs:?} wide, {deep} deep, {swapped}");
                let leaning = upright(0.0, second, height);
                let edges = plates(&upright(0.0, first, height), &leaning, deep / run, swapped);
                assert_eq!(edges_say(&edges), says, "{pose}, on an edge");
                let side = upright(run, first, height);
                let inside = plates(&side, &leaning, deep / run, swapped);
                assert_eq!(edge_in_side_says(&inside), says, "{pose}, in a side");
            }
        }
    }
}

/// An L-plate up the seam, 1 tall: 0.02 wide but for an arm 1 long and 0.02
/// tall, at the seam's foot or at its top.
fn ell(arm_at_the_foot: bool) -> Vec<(f64, f64)> {
    let w = 0.02;
    if arm_at_the_foot {
        vec![
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, w),
            (w, w),
            (w, 1.0),
            (0.0, 1.0),
        ]
    } else {
        vec![
            (0.0, 0.0),
            (w, 0.0),
            (w, 1.0 - w),
            (1.0, 1.0 - w),
            (1.0, 1.0),
            (0.0, 1.0),
        ]
    }
}

/// **Two L-plates whose arms lie on each other are read as deep as the arms
/// run**: 12 zeros at the arms' ends is a crossing, though the plates are
/// 0.24 deep beside the rest of the seam.
#[test]
fn two_l_plates_with_their_arms_together_cross_at_the_arms_ends() {
    let foot = ell(true);
    for (deep, says) in [(0.9, Says::Rest), (12.0, Says::Crossing)] {
        assert_eq!(
            edges_say(&plates(&foot, &foot, deep, false)),
            says,
            "{deep} zeros"
        );
    }
}

/// **Two L-plates whose arms lie apart are read as deep as they are where they
/// lie on each other**: with the arms at the seam's two ends that is over 0.02
/// alone, 0.24 zeros deep, and 600 zeros at the arms' ends are 12 there. Red
/// where a face is weighed at a height that the other does not reach.
#[test]
fn two_l_plates_with_their_arms_apart_are_read_where_both_run() {
    for (deep, says) in [
        (12.0, Says::Rest),
        (45.0, Says::Rest),
        (150.0, Says::InBand),
        (600.0, Says::Crossing),
    ] {
        for swapped in [false, true] {
            let body = plates(&ell(true), &ell(false), deep, swapped);
            assert_eq!(edges_say(&body), says, "{deep} zeros, {swapped}");
        }
    }
}

/// An L and a gallows off a seam 0.5 tall, their arms 20 long, at its foot and at
/// its top.
fn arms_on_a_short_seam() -> ([(f64, f64); 6], [(f64, f64); 6]) {
    let ell = [
        (0.0, 0.0),
        (20.0, 0.0),
        (20.0, 0.1),
        (1.0, 0.1),
        (1.0, 0.5),
        (0.0, 0.5),
    ];
    let gallows = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 0.4),
        (20.0, 0.4),
        (20.0, 0.5),
        (0.0, 0.5),
    ];
    (ell, gallows)
}

/// **An L beside a wide plate and beside a gallows, on a seam 0.5 tall with arms
/// 20 long, rests** where it leans in by less than the band over what the two
/// share, by pass 5 on an edge of both.
#[test]
fn an_arm_past_a_short_seam_rests_within_the_band() {
    let (ell, gallows) = arms_on_a_short_seam();
    let wide = upright(0.0, 1.0, 0.5);
    for other in [&gallows[..], &wide[..]] {
        for (deep, says) in [
            (0.3, Says::Rest),
            (0.9, Says::Rest),
            (5.0, Says::InBand),
            (11.0, Says::Crossing),
        ] {
            for [first, second] in [[&ell[..], other], [other, &ell[..]]] {
                let body = plates(first, second, deep, false);
                assert_eq!(edges_say(&body), says, "{deep} zeros, {first:?}");
            }
        }
    }
}

/// **A round face runs as far as its rim at each height**: a half disc, of radius
/// 1 with its flat side on the line, beside a strip that runs 2 over part of the
/// height, shares with it no less than its rim's least there and no more than
/// its greatest.
#[test]
fn a_round_face_runs_to_its_rim_at_each_height() {
    let outline = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let mut disc = grown(&outline, (-1.0, 0.0), Point3::new);
    let top = crate::test_support_fixtures::face_facing(&disc, 1.0);
    let (at, _) = disc
        .half_edges()
        .find(|(_, h)| disc.get_loop(h.parent_loop).unwrap().face == top)
        .unwrap();
    let round = plant_disc_face(&mut disc, at, Point3::origin(), 0.5, Tol::witness()).face;
    let line = (Point3::origin(), Vec3::unit_y());
    let face = crate::wedge_reach::profile(&disc, round, line, Vec3::unit_x()).unwrap();
    for (low, high) in [(-0.5, 0.5), (0.3, 0.5), (0.45, 0.6), (-0.49, -0.4)] {
        let strip = |run| geom_brep::extent::RunProfile {
            below: vec![[(low, run), (high, run)]],
            above: vec![[(low, run), (high, run)]],
        };
        let shared = geom_brep::extent::shared_run(&face, &strip(2.0), band());
        let nearest = f64::max(low, -high).max(0.0);
        let exact = (0.25 - nearest * nearest).sqrt();
        let (below, above) = (shared.below().length(), shared.above().length());
        assert!(
            below <= exact + 1e-9 && exact <= above + 1e-9 && above <= 0.5 + 1e-6,
            "{low} to {high}: {below} to {above}, {exact}"
        );
    }
}

/// A solid 1 tall over `section`, in `(x, y)`.
fn tall(section: &[(f64, f64)]) -> Body<f64> {
    grown(section, (0.0, 1.0), Point3::new)
}

/// [`tall`], made upside down and turned over, so that its edges up run the
/// other way.
fn turned_over(section: &[(f64, f64)]) -> Body<f64> {
    let over: Vec<_> = section.iter().rev().map(|&(x, y)| (x, -y)).collect();
    grown(&over, (-1.0, 0.0), |x, y, z| Point3::new(x, -y, -z))
}

/// The two solids in one body, the second ahead where `swapped`.
fn both(mut solids: [Body<f64>; 2], swapped: bool) -> Body<f64> {
    if swapped {
        solids.reverse();
    }
    let mut body = Body::<f64>::new();
    for solid in &solids {
        crate::instance::graft_disjoint(&mut body, solid).unwrap();
    }
    body
}

/// **Two slabs, each with its side split up the seam into a strip 0.02 wide and
/// one 2 wide, are read by how deep the long strips go into each other**, with
/// the short strips on either side of the seam and each slab's edge running
/// either way, so that the two short strips are both wedges' first bounds, both
/// their second, or one of each. The sides turn by nothing over the short
/// strips. Red where a half turn's wedge answers by one of its bounds alone.
#[test]
fn slabs_split_at_the_seam_are_read_over_the_strip_that_a_sheet_runs_beside() {
    for (deep, says) in [
        (-90.0, Says::Rest),
        (-5.0, Says::Rest),
        (0.9, Says::Rest),
        (5.0, Says::InBand),
        (11.0, Says::Crossing),
        (90.0, Says::Crossing),
    ] {
        let dip = deep * band().zero();
        for way in 0..8 {
            let [up, swapped, over] = [1, 2, 4].map(|bit| way & bit != 0);
            // A slab's side from its short strip's end by the seam to its
            // long one's, `off` past `x = 0` there, its back at `back`.
            let slab = |off: f64, back: f64| {
                let y = if up { 1.0 } else { -1.0 };
                let mut ring = vec![
                    (back, -0.02 * y),
                    (0.0, -0.02 * y),
                    (0.0, 0.0),
                    (off, 2.0 * y),
                    (back, 2.0 * y),
                ];
                if (back > 0.0) == up {
                    ring.reverse();
                }
                ring
            };
            let second = slab(-dip, 0.5);
            let second = if over {
                turned_over(&second)
            } else {
                tall(&second)
            };
            let body = both([tall(&slab(0.0, -0.5)), second], swapped);
            let pose = format!("{deep} deep, up {up}, swapped {swapped}, turned {over}");
            assert_eq!(edges_say(&body), says, "{pose}");
        }
    }
}

/// **A solid in the material about a slit crosses it**, a slit 11 zeros wide at
/// 1 deep, however narrow the solid is.
#[test]
fn a_solid_in_the_material_about_a_slit_crosses() {
    let half = 5.5 * band().zero();
    let slit = vec![
        (0.0, 0.0),
        (-half, 1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 1.0),
        (half, 1.0),
    ];
    for wide in [0.02, 0.5] {
        for lean in [-1.0, 0.0, 1.0] {
            let foot = |side: f64| (wide * (side + lean), -2.0 * wide);
            let solid = vec![(0.0, 0.0), foot(-1.0), foot(1.0)];
            for swapped in [false, true] {
                let body = both([tall(&slit), tall(&solid)], swapped);
                assert_eq!(edges_say(&body), Says::Crossing, "{wide} wide, {lean}");
            }
        }
    }
}

/// **A thin wedge, and a slit, whose shorter side runs no farther than its two
/// sides stay within the band is refused as degenerate**: 40 zeros open at 1
/// deep, 0.8 where the short side ends. Red where the turn of the two is
/// weighed over the edge's length.
#[test]
fn a_wedge_that_is_open_past_its_short_side_alone_is_refused() {
    let open = 40.0 * band().zero();
    let thin = vec![
        (0.0, 0.0),
        (0.02, 0.0),
        (0.02, -0.5),
        (1.0, -0.5),
        (1.0, open),
    ];
    let slit = vec![
        (0.0, 0.0),
        (1.0, open),
        (1.0, 1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, -0.5),
        (0.02, -0.5),
        (0.02, 0.0),
    ];
    for (what, section) in [("thin", thin), ("slit", slit)] {
        let body = tall(&section);
        let geo = snapshot(&body);
        let [edge] = up_the_seam(&geo)[..] else {
            panic!("{what}: one edge")
        };
        let read = wedge(
            &body,
            &EdgeAt::line(edge),
            Point3::new(0.0, 0.0, 0.5),
            band(),
        );
        assert!(
            matches!(read, Err(WedgeRefusal::Unread(_, TouchUnread::Degenerate))),
            "{what}: {:?}",
            read.err()
        );
    }
}

/// **A thin blade straight down into a narrow face crosses it**: 40 zeros open
/// at 1 deep, one of its sides square to the face, the other so nearly that the
/// face runs beside it by 0.8 zeros. Red where a wall behind a face is weighed
/// over that alone, and not with how far it goes down.
#[test]
fn a_blade_square_to_a_narrow_face_crosses_it() {
    let open = 40.0 * band().zero();
    let post = [(-2.0, -0.02), (0.0, -0.02), (0.0, 0.02), (-2.0, 0.02)];
    for side in [1.0, -1.0] {
        let mut blade = vec![(0.0, 0.0), (-1.0, side * open), (-1.0, 0.0)];
        if side < 0.0 {
            blade.reverse();
        }
        for swapped in [false, true] {
            let body = both([tall(&post), tall(&blade)], swapped);
            assert_eq!(edge_in_side_says(&body), Says::Crossing, "{side}");
        }
    }
}

/// **A plate that leans 200 zeros into a disc crosses it**, along a line through
/// the disc's middle and the one vertex of its rim, square to which neither
/// that vertex nor the rim's middle stands off the line. Red where a curved
/// boundary is read at its ends and its middle alone.
#[test]
fn a_plate_that_leans_into_a_disc_crosses_it() {
    let tol = Tol::witness();
    let square = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
    let mut host = grown(&square, (-1.0, 0.0), Point3::new);
    let top = crate::test_support_fixtures::face_facing(&host, 1.0);
    let (at, _) = host
        .half_edges()
        .find(|(_, h)| host.get_loop(h.parent_loop).unwrap().face == top)
        .unwrap();
    let disc = plant_disc_face(&mut host, at, Point3::origin(), 1.0, tol).face;
    for (deep, says) in [(0.9, Says::Rest), (200.0, Says::Crossing)] {
        let dip = deep * band().zero();
        let plate = [(0.0, 0.0), (0.9, -dip), (0.9, 0.5), (0.0, 0.5)];
        let plate = grown(&plate, (-0.5, 0.5), |y, z, x| Point3::new(x, y, z));
        let mut body = host.clone();
        crate::instance::graft_disjoint(&mut body, &plate).unwrap();
        let geo = snapshot(&body);
        let on = |p: Point3<f64>| p.y.abs() < 1e-12 && p.z.abs() < 1e-12;
        let mut edges = geo.edges.iter().filter(|e| on(e.p0) && on(e.p1));
        let edge = edges.next().unwrap();
        let sides = edge_in_face_sides(&body, edge, disc, Point3::origin(), band());
        assert_eq!(said(sides), says, "{deep} zeros");
    }
}

/// An L-plate up the seam whose arm carries a post `past` the seam's plane into
/// the other side at the arm's height and leaning by `tilt` per unit up, over
/// the outline `along`.
fn ell_with_a_post(along: [(f64, f64); 4], past: f64, tilt: f64) -> Body<f64> {
    let tol = Tol::witness();
    let solid = |outline: &[(f64, f64)], from: f64, front: &dyn Fn(f64) -> f64| {
        let mut body = grown(outline, (from, 0.0), |y, z, x| {
            Point3::new(if x < 0.0 { x } else { front(z) }, y, z)
        });
        describe_as_intersections(&mut body, tol);
        crate::test_support::finished("a part", body, tol)
    };
    let plate = solid(&ell(true), -0.5, &|_| 0.0);
    let post = solid(&along, -0.4, &|z| past + tilt * (z - 0.01));
    match crate::union(&plate, &post, tol).unwrap() {
        crate::BooleanResult::Body(out) => Body::clone(&out.body),
        crate::BooleanResult::Empty => panic!("a union of two solids"),
    }
}

/// **Solids that go into each other past the wall that ends an arm are found
/// there**: beside the seam the two L's rest, and a post on the first's arm
/// that reaches past the seam's plane, square, slanted or leaning, is found by
/// its four edges through the second's arm. Drawn back from the plane it is no
/// finding. A post whose side is flush with the arm's makes one face with it
/// that runs as far at the second arm's height, and the line reads that itself.
#[test]
fn a_post_past_an_arms_end_is_found_by_its_edges_or_by_the_line() {
    let square = [(0.5, 0.01), (0.9, 0.01), (0.9, 1.0), (0.5, 1.0)];
    let slanted = [(0.3, 0.01), (0.5, 0.01), (0.95, 1.0), (0.6, 1.0)];
    for along in [square, slanted] {
        for (past, tilt, lean, says, pierces) in [
            (0.3, 0.0, 12.0, Says::Rest, 4),
            (0.3, 0.2, 0.5, Says::Rest, 4),
            (1e-3, 0.0, 12.0, Says::Rest, 4),
            (0.0, 0.02, 12.0, Says::Rest, 4),
            (-0.2, 0.0, 12.0, Says::Rest, 0),
            (0.0, 0.0, 0.5, Says::Rest, 0),
            (0.0, 0.0, 12.0, Says::Crossing, 2),
        ] {
            let pose = format!("{along:?} past {past}, tilt {tilt}, {lean} deep");
            let mut body = ell_with_a_post(along, past, tilt);
            let slope = lean * band().zero();
            let mut second = grown(&ell(false), (0.0, 0.5), |y, z, x| {
                Point3::new(x - slope * y, y, z)
            });
            describe_as_intersections(&mut second, Tol::witness());
            crate::instance::graft_disjoint(&mut body, &second).unwrap();
            assert_eq!(edges_say(&body), says, "{pose}");
            let assembled = crate::Assembled::of_solids(body);
            let stands = crate::finish_assembled(assembled, Tol::witness()).unwrap();
            let pierced = stands.findings.iter().filter(|e| {
                matches!(
                    e,
                    ValidationError::UnrecordedContact {
                        contact: CensusContact::EdgeFacePierce { .. },
                        ..
                    }
                )
            });
            assert_eq!(pierced.count(), pierces, "{pose}: {:?}", stands.findings);
        }
    }
}

/// **Arms that share a height only near their tips are read there**: a foot arm
/// that rises to the middle of the seam as it runs out, and a top arm that
/// comes down to it, with nothing of either between the arm and the seam at that
/// height.
#[test]
fn arms_that_share_a_height_near_their_tips_are_read_at_the_tips() {
    let rising = [
        (0.0, 0.0),
        (1.0, 0.5),
        (1.0, 0.6),
        (0.02, 0.1),
        (0.02, 1.0),
        (0.0, 1.0),
    ];
    let falling = [
        (0.0, 0.0),
        (0.02, 0.0),
        (0.02, 0.9),
        (1.0, 0.4),
        (1.0, 0.5),
        (0.0, 1.0),
    ];
    for (deep, says) in [
        (0.9, Says::Rest),
        (5.0, Says::InBand),
        (12.0, Says::Crossing),
    ] {
        for swapped in [false, true] {
            let body = plates(&rising, &falling, deep, swapped);
            assert_eq!(edges_say(&body), says, "{deep} zeros, {swapped}");
        }
    }
}

/// **Two L's with their arms apart, up the seam inside the first one's side**,
/// are read where both run by pass 4 too.
#[test]
fn an_l_inside_the_side_of_another_is_read_where_both_run() {
    let w = 0.02;
    let side = [
        (-1.0, 0.0),
        (1.0, 0.0),
        (1.0, w),
        (w, w),
        (w, 1.0),
        (-1.0, 1.0),
    ];
    for (deep, says) in [
        (12.0, Says::Rest),
        (150.0, Says::InBand),
        (600.0, Says::Crossing),
    ] {
        for swapped in [false, true] {
            let body = plates(&side, &ell(false), deep, swapped);
            assert_eq!(edge_in_side_says(&body), says, "{deep} zeros, {swapped}");
        }
    }
}

/// **An L beside a gallows is no interference where the two go into each other
/// by less than the band over what they share**, though a lean that is 0.9 zeros
/// over the 1 that both run is 18 at the arms' ends; past the band over what
/// they share, it is one.
#[test]
fn an_l_beside_a_gallows_interferes_past_the_band_alone() {
    let (ell, gallows) = arms_on_a_short_seam();
    for (deep, interferes) in [(0.0, false), (0.9, false), (-0.9, false), (12.0, true)] {
        for swapped in [false, true] {
            let both = crate::Assembled::of_solids(plates(&ell, &gallows, deep, swapped));
            let findings = crate::finish_assembled(both, Tol::witness())
                .unwrap()
                .findings;
            let found = findings.iter().any(|e| {
                matches!(
                    e,
                    ValidationError::TouchInterference { .. }
                        | ValidationError::SameSideInterference { .. }
                )
            });
            assert_eq!(found, interferes, "{deep} zeros, {swapped}: {findings:?}");
        }
    }
}
