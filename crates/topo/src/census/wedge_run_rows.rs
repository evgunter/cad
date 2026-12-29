//! Rows of the lever that a line's wedges are read at ([`sheet_reach`]): how
//! far a planar face runs from the line, and not how long the line is.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// Two plates with outlines `first` and `second` in `(y, z)`, 0.5 thick, on
/// the two sides of `x = 0`; the second leans into the first by `lean` zeros
/// of the band per unit of `y`, and is made ahead of it where `swapped`.
fn plates(first: &[(f64, f64)], second: &[(f64, f64)], lean: f64, swapped: bool) -> Body<f64> {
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
enum Says {
    Rest,
    Crossing,
    InBand,
}

/// Pass 5's reading of the two plates' edges up the seam.
fn edges_say(body: &Body<f64>) -> Says {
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
    match edge_in_face_sides(body, &geo, edge, side.unwrap().key, p, band()) {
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

/// **A face's run is read whole, and not beside the part of the seam where
/// the other runs too.** With the arms at the seam's two ends the plates lie
/// on each other over 0.02 alone, 0.24 zeros deep there, and are read as
/// crossing at the arms' run
/// (`work/honeone/a-line-wedge-weighs-a-face-beyond-the-part-beside-the-span.md`).
#[test]
fn two_l_plates_with_their_arms_apart_are_read_at_the_arms_run() {
    let body = plates(&ell(true), &ell(false), 12.0, false);
    assert_eq!(edges_say(&body), Says::Crossing);
}

/// Two solids 1 tall over `sections`, in `(x, y)`, the second made ahead where
/// `swapped`.
fn beside(sections: [Vec<(f64, f64)>; 2], swapped: bool) -> Body<f64> {
    let mut sections = sections;
    if swapped {
        sections.reverse();
    }
    let mut body = Body::<f64>::new();
    for section in &sections {
        let solid = grown(section, (0.0, 1.0), Point3::new);
        crate::instance::graft_disjoint(&mut body, &solid).unwrap();
    }
    body
}

/// **Two slabs, each with its side split up the seam into a strip 0.02 wide and
/// one 2 wide, are read by how deep the long strips go into each other**, with
/// the short strips on either side of the seam, so that each is the wedge's
/// first bound and its second. The sides turn by nothing over the short strips.
/// Red where a half turn's wedge answers by one of its bounds alone.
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
        for (up, swapped) in [(true, false), (true, true), (false, false), (false, true)] {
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
            let body = beside([slab(0.0, -0.5), slab(-dip, 0.5)], swapped);
            let pose = format!("{deep} deep, up {up}, swapped {swapped}");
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
                let body = beside([slit.clone(), solid.clone()], swapped);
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
        let body = grown(&section, (0.0, 1.0), Point3::new);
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
